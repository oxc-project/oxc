use oxc_formatter_core::{FormatSession, LineEnding, LineWidth};
use oxc_parser::Source;
use oxc_span::SourceType;

use crate::options::TrailingCommas;
use crate::{JsFormatOptions, format_with_session};

/// Helper for:
/// - Parse a snippet ([`format_with_session`]'s gate: any parse diagnostic rejects)
/// - and format it to a string with trailing whitespace trimmed
///
/// Formats on the parent session (same arena; embeds inside the snippet
/// dispatch through the parent's services).
///
/// # Panics
/// Panics if the formatted IR is invalid or unbalanced, indicating a formatter bug.
fn parse_and_build<'a>(
    session: &FormatSession<'a>,
    source: Source<'a>,
    options: JsFormatOptions,
) -> Option<String> {
    let formatted = format_with_session(session, source, options).result.ok()?;
    let mut code = formatted.print().unwrap().into_code();
    code.truncate(code.trim_end().len());
    Some(code)
}

/// Options for a JS/TS snippet formatted to a string and re-embedded into the comment text.
///
/// - `line_ending` is `Lf`: the comment is IR text which only takes `\n`, the host converts once at the end
/// - `jsdoc` / `sort_imports` / `sort_tailwindcss` are disabled (top-level concerns)
pub(super) fn snippet_options(format_options: &JsFormatOptions, width: usize) -> JsFormatOptions {
    let width = u16::try_from(width).unwrap_or(80).clamp(1, LineWidth::MAX);
    JsFormatOptions {
        line_ending: LineEnding::Lf,
        line_width: LineWidth::try_from(width).unwrap(),
        jsdoc: None,
        sort_imports: None,
        sort_tailwindcss: None,
        ..format_options.clone()
    }
}

/// Returns `true` if the fenced code block language is JS/TS/JSX/TSX (case-insensitive).
pub(super) fn is_js_ts_lang(lang: &str) -> bool {
    ["js", "javascript", "jsx", "ts", "typescript", "tsx"]
        .iter()
        .any(|name| lang.eq_ignore_ascii_case(name))
}

/// Count unescaped backticks on a line and update template literal depth.
/// Returns the new depth after processing the line.
///
/// Handles `${...}` expressions inside template literals: when inside a template
/// (depth > 0) and `${` is encountered, we push a brace depth. Closing `}` at
/// the template expression level restores the template context.
pub(super) fn update_template_depth(line: &str, mut depth: u32) -> u32 {
    let bytes = line.as_bytes();
    let mut i = 0;
    // Track nested `${...}` expression brace depth as a stack.
    // Each entry represents the brace nesting depth within a template expression.
    let mut expr_brace_depth: smallvec::SmallVec<[u32; 4]> = smallvec::SmallVec::new();
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2; // skip escaped character
            continue;
        }
        if bytes[i] == b'`' {
            if expr_brace_depth.is_empty() {
                // Not inside a `${...}` expression
                if depth == 0 {
                    depth += 1;
                } else {
                    depth -= 1;
                }
            } else {
                // Inside a `${...}` expression — this starts a nested template
                expr_brace_depth.push(0);
            }
        } else if depth > 0 && bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
            // Entering a template expression `${`
            expr_brace_depth.push(0);
            i += 2;
            continue;
        } else if !expr_brace_depth.is_empty() && bytes[i] == b'{' {
            // Nested brace inside a template expression
            if let Some(last) = expr_brace_depth.last_mut() {
                *last += 1;
            }
        } else if !expr_brace_depth.is_empty()
            && bytes[i] == b'}'
            && let Some(last) = expr_brace_depth.last_mut()
        {
            if *last == 0 {
                // Closing the `${...}` expression
                expr_brace_depth.pop();
            } else {
                *last -= 1;
            }
        }
        i += 1;
    }
    depth
}

/// Format a JS/TS/JSX snippet extracted from a JSDoc comment.
///
/// This is a JSDoc-specific helper, NOT a generic embedded-language formatter.
/// JSDoc snippets are standalone comment fragments rather than parent-integrated IR:
/// the snippet itself formats in-crate on the parent session (no dispatcher round trip)
/// and returns a string for line-by-line splicing into the surrounding comment,
/// while embeds INSIDE the snippet (css-in-js, …) dispatch through the session normally.
///
/// The snippet inherits the parent session's `InputKind` and dispatch depth AS-IS
/// (the fence boundary is not a dispatch; the same interim shape as the string
/// channel's fresh-session reset on the oxfmt side).
///
/// JSDoc-specific behaviour (inline comments below give the full rationale):
/// - object-literal wrap for `{`-leading snippets
/// - TSX → JSX fallback (TSX first so TS generics aren't miss-parsed)
/// - `sort_imports` / `sort_tailwindcss` are disabled (top-level concerns)
///
/// Returns `None` on parse failure, the pass-through gate every caller uses.
pub(super) fn format_jsdoc_js_snippet(
    code: &str,
    print_width: usize,
    format_options: &JsFormatOptions,
    session: &FormatSession<'_>,
) -> Option<String> {
    let base_options = snippet_options(format_options, print_width);

    // Try to parse and format with the given source type
    let try_format = |code: &str, source_type: SourceType| {
        let source = Source::from_str(code, source_type, session.allocator());
        parse_and_build(session, source, base_options.clone())
    };

    // If code starts with `{`, try expression wrapping FIRST to handle object
    // literals like `{ key: value }` that would otherwise parse as block statements
    // with labels. The upstream plugin uses `parser: "json"` for this case.
    let trimmed = code.trim();
    if trimmed.starts_with('{') {
        // Use TrailingCommas::None for object literals since JSON-like code
        // shouldn't have trailing commas
        let obj_options =
            JsFormatOptions { trailing_commas: TrailingCommas::None, ..base_options.clone() };

        let try_format_obj = |source_type: SourceType| -> Option<String> {
            let wrapped = Source::from_strs(["(", trimmed, ")"], source_type, session.allocator());
            let formatted = parse_and_build(session, wrapped, obj_options.clone())?;
            // Remove the wrapping parens and trailing semicolon
            if let Some(inner) = formatted.strip_prefix('(')
                && let Some(inner) = inner.strip_suffix(");")
            {
                // Validate the unwrapped result: the formatter may add its own
                // parens (e.g., `({ obj })("args")`) causing the unwrap to
                // produce invalid code. Reject if there's content after the
                // closing `}`, which indicates a call expression, not a pure
                // object literal.
                let trimmed_inner = inner.trim();
                if !trimmed_inner.ends_with('}') {
                    return None;
                }
                return Some(String::from(inner));
            }
            Some(formatted)
        };

        // If the original has quoted keys (JSON-like), reject formatting since
        // the JS formatter removes unnecessary quotes. Upstream uses `parser: "json"`
        // which preserves quoted keys; we don't have a JSON formatter.
        let has_quoted_keys = trimmed.contains('"') && trimmed.find('"') < trimmed.find('}');
        if !has_quoted_keys {
            if let Some(result) = try_format_obj(SourceType::jsx()) {
                return Some(result);
            }
            if let Some(result) = try_format_obj(SourceType::tsx()) {
                return Some(result);
            }
        }

        // Upstream (utils.ts:248-274) tries JSON for `{`-starting code and
        // falls back to keeping the original if JSON fails — it does NOT
        // reformat as JavaScript. Matching that: if the object-literal
        // approach failed, return None (pass-through) instead of trying
        // regular JS formatting, which would alter semantics (e.g., removing
        // quotes from object keys, or reformatting pseudo-code).
        return None;
    }

    // Try TSX first — it's a superset of JSX and correctly handles TypeScript
    // generics like `getItem<number>(...)` that JSX would mangle into comparisons.
    if let Some(result) = try_format(code, SourceType::tsx()) {
        return Some(result);
    }
    if let Some(result) = try_format(code, SourceType::jsx()) {
        return Some(result);
    }

    None
}

/// Format a JSDoc type expression using the formatter (simulating upstream's `formatType()`).
///
/// Wraps the type as `type __t = {type_str};`, parses as TSX, formats, then extracts
/// the formatted type. Handles `...Type` rest params by formatting the inner type separately.
/// Returns `None` on parse/format failure, or if formatting does not change the type.
/// `type_options` must already have `jsdoc: None` to prevent recursive formatting.
///
/// String literals (`"..."` and `'...'`) are protected from the formatter by replacing
/// them with placeholder identifiers before formatting, then restoring afterwards.
/// This matches the upstream prettier-plugin-jsdoc's `withoutStrings()` approach,
/// preventing the formatter from changing quote style inside type expressions.
pub(super) fn format_type_via_formatter(
    type_str: &str,
    type_options: &JsFormatOptions,
    session: &FormatSession<'_>,
) -> Option<String> {
    if type_str.is_empty() {
        return None;
    }

    let allocator = session.allocator();

    // Handle rest/spread prefix: convert `...Type` to `(Type)[]`, format, then strip
    // the trailing `[]` and prepend `...`. Same approach as upstream's `formatType()`.
    //
    // As in upstream, a type which needs parentheses to be an array element keeps them
    // (e.g. `...A | B` -> `...(A | B)`). The formatter removes them when they're not needed.
    let formatted = if let Some(rest) = type_str.strip_prefix("...") {
        let rest = rest.trim_start();
        if rest.is_empty() {
            return None;
        }

        let source =
            Source::from_strs(["type __t = (", rest, ")[];"], SourceType::tsx(), allocator);
        let mut formatted =
            format_type_via_formatter_impl(source, type_options, session, "...".len())?;
        formatted.replace_range(..3, "...");

        let inner = formatted.strip_suffix("[]")?;
        formatted.truncate(inner.len());

        formatted
    } else {
        // Fast path: skip the expensive parse+format cycle for types that the TS
        // formatter won't change. Types without union/intersection operators, object
        // literals, function arrows, or parenthesized expressions are already in
        // their final form after `normalize_type()`.
        if !needs_formatter_pass(type_str) {
            return None;
        }

        // Let the TS formatter handle quote conversion naturally, matching Prettier's
        // TS parser which uses the configured quote style (double by default).
        // No string literal protection needed — the formatter should convert quotes.
        let source =
            Source::from_strs(["type __t = ", type_str, ";"], SourceType::tsx(), allocator);
        format_type_via_formatter_impl(source, type_options, session, 0)?
    };

    if formatted == type_str {
        return None;
    }

    Some(formatted)
}

/// Format a type which has been wrapped as `type __t = TYPE;`, and extract the formatted type.
///
/// `source` is the wrapped type. Returns the formatted type, without the `type __t = ` prefix
/// and the trailing `;`.
///
/// `keep_start` is the number of bytes to keep untrimmed from the start.
/// Useful for prepending `...` without shuffling the bytes again.
///
/// Returns `None` on parse/format failure.
fn format_type_via_formatter_impl(
    source: Source<'_>,
    type_options: &JsFormatOptions,
    session: &FormatSession<'_>,
    keep_start: usize,
) -> Option<String> {
    let mut formatted = parse_and_build(session, source, type_options.clone())?;

    // Upstream cleanup:
    // Strip leading whitespace, trailing `;` and newlines, leading `|`, then trim.
    //
    // Matches upstream's regex:
    //   .replace(/^\s*/g, "")     — strip leading whitespace
    //   .replace(/[;\n]*$/g, "")  — strip trailing `;` and newlines
    //   .replace(/^\|/g, "")      — strip leading pipe
    //   .trim()
    //
    // Interior newlines are preserved — the TS formatter's multi-line output
    // for complex types (object literals, function types) is kept as-is.
    //
    // `formatted` is trimmed in place, to avoid allocating a new `String`.
    // Cut off the end first, then work out how much to cut off the start.
    let end = formatted.trim_end_matches([';', '\n']).trim_end().len();
    formatted.truncate(end);

    // Strip the `type __t = ` prefix (11 chars) using slice, matching upstream's
    // `pretty.slice(TYPE_START.length)` approach. This handles both same-line and
    // wrapped output (e.g. `type __t =\n  | ...`).
    debug_assert!(formatted.starts_with("type __t = ") || formatted.starts_with("type __t =\n"));
    let result = formatted.get("type __t = ".len()..)?;

    // `trim_ascii_start` is equivalent to `trim_start` here as the formatter
    // doesn't produce Unicode whitespace in this position, and it's faster
    let mut result = result.trim_ascii_start();
    if let Some(stripped) = result.strip_prefix('|') {
        result = stripped.trim_ascii_start();
    }

    // Can't be empty, as it successfully parsed and printed as a type
    debug_assert_ne!(result, "");

    let start = formatted.len() - result.len() - keep_start;
    formatted.drain(..start);

    Some(formatted)
}

/// Collapse a multi-line TS-formatted type back to a single-line JSDoc type.
///
/// Check if a type expression needs to go through the TS formatter.
///
/// Returns `false` for types that are already in their final form after
/// `normalize_type()` — simple identifiers, dotted names, array shorthand (`T[]`),
/// and generic types without complex structure.
///
/// The TS formatter can only change types that contain:
/// - `|` or `&`: union/intersection types may need wrapping
/// - `{` or `}`: object literal types need spacing
/// - `(` or `)`: parenthesized/function types need formatting
/// - `=>`: function type arrows
/// - Newlines: multi-line types need reformatting
pub(super) fn needs_formatter_pass(type_str: &str) -> bool {
    let bytes = type_str.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'|' | b'&' | b'{' | b'}' | b'(' | b')' | b'\n' => return true,
            b'=' if bytes.get(i + 1) == Some(&b'>') => return true,
            _ => {}
        }
        i += 1;
    }
    false
}
