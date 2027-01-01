use oxc_span::Span;

use crate::{Fix, FixKind, Message, context::ContextHost, oxc_code_short_canonical_name};
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DisableDirective {
    NextLine,
    Line,
    Section,
}

impl Message {
    pub(crate) fn add_ignore_fix(
        &mut self,
        section_offset: u32,
        section_source_text: &str,
        host: Option<&ContextHost<'_>>,
    ) {
        // If the error is exactly at the section offset and has 0 span length, it means that the file is the problem
        // and attaching a ignore comment would not ignore the error.
        // This is because the ignore comment would need to be placed before the error offset, which is not possible.
        if self.span.start == 0 && self.span.end == 0 {
            return;
        }

        let start = self.span.start as usize;
        let end = self.span.end as usize;

        if start > end
            || end > section_source_text.len()
            || !section_source_text.is_char_boundary(start)
            || !section_source_text.is_char_boundary(end)
        {
            return;
        }

        let Some(rule_name) = oxc_code_short_canonical_name(&self.error.code) else { return };

        let mut line_fix =
            disable_for_this_line(&rule_name, self.span.start, section_offset, section_source_text);
        let mut fixes = Vec::with_capacity(2);
        if host.is_none_or(|host| {
            protect_multiline_text(host, &rule_name, self.span.start, &mut line_fix)
        }) {
            fixes.push(line_fix);
        }
        fixes.push(disable_for_this_section(&rule_name, section_offset, section_source_text));
        self.fixes.extend_fix(fixes);
    }
}

// A line-start directive inside a template, continued string or block comment
// becomes part of its contents. Move it to a JavaScript boundary on the same line.
fn protect_multiline_text(
    host: &ContextHost<'_>,
    rule_name: &str,
    error: u32,
    fix: &mut Fix,
) -> bool {
    let start = fix.span.start;
    let source = host.source_text();
    if start == 0 || !matches!(source.as_bytes()[start as usize - 1], b'\n' | b'\r') {
        return true;
    }

    let script = host.current_sub_host();
    if let Some(literal) = script.multiline_literal_at(start) {
        if literal.end <= error && literal.source_text(source).ends_with("${") {
            // A line break immediately after ${ is always legal, even in a tagged template.
            let newline = if source[..start as usize].ends_with("\r\n") { "\r\n" } else { "\n" };
            fix.span = Span::empty(literal.end);
            fix.content = Cow::Owned(format!("// oxlint-disable-next-line {rule_name}{newline}"));
            return true;
        }
    } else if script.comment_span_at(start - 1).is_none() {
        return true;
    }

    let end =
        source[error as usize..].find(['\n', '\r']).map_or(source.len(), |n| error as usize + n);
    #[expect(clippy::cast_possible_truncation)]
    let mut end = end as u32;
    if (end as usize) < source.len()
        && let Some(text) = script.jsx_text_at_line_start(end + 1)
    {
        if text.start <= error {
            return false;
        }
        fix.span = Span::empty(text.start);
        fix.content = Cow::Owned(format!("{{/* oxlint-disable-line {rule_name} */}}"));
        return true;
    }
    if let Some(literal) = script.multiline_literal_at(end) {
        end = literal.start;
    } else if let Some(comment) = script.comment_span_at(end.saturating_sub(1)) {
        end = comment.start;
    }
    // If both ends of the line are inside the same token there is no safe line edit.
    if end <= error
        || script.jsx_text_at_line_start(end).is_some()
        || script.inside_jsx_opening_tag(end)
    {
        return false;
    }
    fix.span = Span::empty(end);
    fix.content = Cow::Owned(format!(" /* oxlint-disable-line {rule_name} */"));
    true
}

fn disable_for_this_line(
    rule_name: &str,
    error_offset: u32,
    section_offset: u32,
    section_source_text: &str,
) -> Fix {
    let bytes = section_source_text.as_bytes();
    let message = format!("Disable {rule_name} for this line");

    // Reuse an inline disable-line comment on the same line when present.
    if let Some(existing_comment_end) = get_inline_disable_line_comment_end(error_offset, bytes) {
        return Fix {
            message: Some(Cow::Owned(message)),
            content: Cow::Owned(format!(" {rule_name}")),
            span: Span::empty(existing_comment_end),
            kind: FixKind::IgnoreFix,
        };
    }

    // Find the line break before the error
    let mut line_break_offset = error_offset;
    for byte in bytes[..error_offset as usize].iter().rev() {
        if *byte == b'\n' || *byte == b'\r' {
            break;
        }
        line_break_offset -= 1;
    }

    let (content_prefix, insert_offset) =
        get_section_insert_position(section_offset, line_break_offset, bytes);

    // Reuse an existing disable-next-line comment when present by appending the rule.
    if let Some(existing_comment_end) =
        get_existing_disable_comment_end(insert_offset, DisableDirective::NextLine, bytes)
    {
        return Fix {
            message: Some(Cow::Owned(message)),
            content: Cow::Owned(format!(" {rule_name}")),
            span: Span::empty(existing_comment_end),
            kind: FixKind::IgnoreFix,
        };
    }

    // Preserve leading indentation from the target line for newly inserted comments.
    let whitespace_range = {
        let start = insert_offset as usize;
        let end = error_offset as usize;

        // make sure that end is at least start to avoid panic
        let end = end.max(start);
        let slice = &bytes[start..end];
        let whitespace_len = slice.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
        &slice[..whitespace_len]
    };
    let whitespace_string = String::from_utf8_lossy(whitespace_range);

    Fix {
        message: Some(Cow::Owned(message)),
        content: Cow::Owned(format!(
            "{content_prefix}{whitespace_string}// oxlint-disable-next-line {rule_name}\n"
        )),
        span: Span::empty(insert_offset),
        kind: FixKind::IgnoreFix,
    }
}

fn disable_for_this_section(
    rule_name: &str,
    section_offset: u32,
    section_source_text: &str,
) -> Fix {
    let bytes = section_source_text.as_bytes();
    let message = format!("Disable {rule_name} for this whole file");

    let (content_prefix, insert_offset) = get_section_insert_position(section_offset, 0, bytes);

    // Reuse an existing section disable comment when present by appending the rule.
    if let Some(existing_comment_end) =
        get_existing_disable_comment_end(insert_offset, DisableDirective::Section, bytes)
    {
        return Fix {
            message: Some(Cow::Owned(message)),
            content: Cow::Owned(format!(" {rule_name}")),
            span: Span::empty(existing_comment_end),
            kind: FixKind::IgnoreFix,
        };
    }

    let content = format!("{content_prefix}// oxlint-disable {rule_name}\n");

    Fix {
        message: Some(Cow::Owned(message)),
        content: Cow::Owned(content),
        span: Span::empty(insert_offset),
        kind: FixKind::IgnoreFix,
    }
}

/// Get the insert position and content prefix for section-based insertions.
///
/// The section source is already sliced at section offset, so offset 0 is the section start.
/// This handles section-start line break detection and shebang lines at the section start.
///
/// Returns (content_prefix, insert_offset) where:
/// - content_prefix: "\n" if we need to add a line break, "" otherwise
/// - insert_offset: the byte offset where the content should be inserted
#[expect(clippy::cast_possible_truncation)]
fn get_section_insert_position(
    section_offset: u32,
    target_offset: u32,
    bytes: &[u8],
) -> (&'static str, u32) {
    if target_offset == 0 {
        if bytes.starts_with(b"#!") {
            // Shebang present, insert after the first line.
            let mut shebang_end = 0;
            for (i, &byte) in bytes.iter().enumerate() {
                if byte == b'\n' {
                    shebang_end = i + 1;
                    break;
                }
            }
            return ("", shebang_end as u32);
        }

        if section_offset == 0 {
            // Full file starts at offset 0, insert before first byte with no extra newline.
            return ("", 0);
        }

        // Section starts at a line break, insert after it.
        if bytes.first() == Some(&b'\n') {
            return ("", 1);
        }
        if bytes.first() == Some(&b'\r') && bytes.get(1) == Some(&b'\n') {
            return ("", 2);
        }

        // Section starts in the middle of a line, prepend a newline.
        ("\n", 0)
    } else {
        // Insertion point was derived from a line start in the section slice.
        ("", target_offset)
    }
}

#[expect(clippy::cast_possible_truncation)]
fn get_inline_disable_line_comment_end(error_offset: u32, bytes: &[u8]) -> Option<u32> {
    let error_offset = error_offset as usize;
    if error_offset > bytes.len() {
        return None;
    }

    let mut line_end = error_offset;
    while line_end < bytes.len() && !matches!(bytes[line_end], b'\n' | b'\r') {
        line_end += 1;
    }

    let comment_start = bytes[error_offset..line_end].windows(2).position(|w| w == b"//")?;
    let comment_offset = error_offset + comment_start;

    get_disable_comment_end_at_comment_start(comment_offset, DisableDirective::Line, bytes)
        .map(|offset| offset as u32)
}

fn get_disable_comment_end_at_line_start(
    line_start: usize,
    directive: DisableDirective,
    bytes: &[u8],
) -> Option<usize> {
    if line_start > bytes.len() {
        return None;
    }

    if line_start > 0 && !matches!(bytes[line_start - 1], b'\n' | b'\r') {
        return None;
    }

    get_disable_comment_end_at_comment_start(line_start, directive, bytes)
}

#[expect(clippy::cast_possible_truncation)]
fn get_existing_disable_comment_end(
    insert_offset: u32,
    directive: DisableDirective,
    bytes: &[u8],
) -> Option<u32> {
    let insert_offset = insert_offset as usize;

    if insert_offset > bytes.len() {
        return None;
    }

    // First check the insertion line itself (e.g. section offsets that already point at a comment).
    if let Some(line_end) = get_disable_comment_end_at_line_start(insert_offset, directive, bytes) {
        return Some(line_end as u32);
    }

    if insert_offset == 0 {
        return None;
    }

    // We only merge when insertion happens at the start of a line.
    if !matches!(bytes[insert_offset - 1], b'\n' | b'\r') {
        return None;
    }

    // Then check the line immediately above the insertion point.
    let mut line_end = insert_offset;
    while line_end > 0 && matches!(bytes[line_end - 1], b'\n' | b'\r') {
        line_end -= 1;
    }

    if line_end == 0 {
        return None;
    }

    let mut line_start = line_end;
    while line_start > 0 && !matches!(bytes[line_start - 1], b'\n' | b'\r') {
        line_start -= 1;
    }

    get_disable_comment_end_at_line_start(line_start, directive, bytes)
        .map(|line_end| line_end as u32)
}

fn get_disable_comment_end_at_comment_start(
    comment_start: usize,
    directive: DisableDirective,
    bytes: &[u8],
) -> Option<usize> {
    if comment_start > bytes.len() {
        return None;
    }

    let mut line_end = comment_start;
    while line_end < bytes.len() && !matches!(bytes[line_end], b'\n' | b'\r') {
        line_end += 1;
    }

    // Parse a single-line comment in place and ensure it starts with the expected directive.
    let line = &bytes[comment_start..line_end];
    let mut idx = 0;

    while idx < line.len() && matches!(line[idx], b' ' | b'\t') {
        idx += 1;
    }

    if !line[idx..].starts_with(b"//") {
        return None;
    }
    idx += 2;

    while idx < line.len() && matches!(line[idx], b' ' | b'\t') {
        idx += 1;
    }

    let matched_directive_len = match directive {
        DisableDirective::NextLine => {
            if line[idx..].starts_with(b"oxlint-disable-next-line") {
                Some(b"oxlint-disable-next-line".len())
            } else if line[idx..].starts_with(b"eslint-disable-next-line") {
                Some(b"eslint-disable-next-line".len())
            } else {
                None
            }
        }
        DisableDirective::Line => {
            if line[idx..].starts_with(b"oxlint-disable-line") {
                Some(b"oxlint-disable-line".len())
            } else if line[idx..].starts_with(b"eslint-disable-line") {
                Some(b"eslint-disable-line".len())
            } else {
                None
            }
        }
        DisableDirective::Section => {
            if line[idx..].starts_with(b"oxlint-disable") {
                Some(b"oxlint-disable".len())
            } else if line[idx..].starts_with(b"eslint-disable") {
                Some(b"eslint-disable".len())
            } else {
                None
            }
        }
    }?;
    idx += matched_directive_len;

    // Avoid matching prefixes like "oxlint-disable-next-line-foo".
    if idx < line.len() && !matches!(line[idx], b' ' | b'\t') {
        return None;
    }

    // Match the same description forms as `DisableDirectivesBuilder::get_rule_names`:
    // - `--` anywhere
    // - a single `-` surrounded by whitespace
    let merge_end = find_description_start_offset(&line[idx..])
        .map_or(line_end, |pos| comment_start + idx + pos);

    Some(merge_end)
}

fn find_description_start_offset(text: &[u8]) -> Option<usize> {
    let mut previous = None;

    for (index, &ch) in text.iter().enumerate() {
        if ch != b'-' {
            previous = Some(ch);
            continue;
        }

        let next = text.get(index + 1).copied();
        let is_description_start = next.is_some_and(|c| {
            c == b'-'
                || (previous.is_some_and(|p: u8| p.is_ascii_whitespace())
                    && c.is_ascii_whitespace())
        });

        if is_description_start {
            return Some(index);
        }

        previous = Some(ch);
    }

    None
}

#[cfg(test)]
#[expect(clippy::cast_possible_truncation)]
mod tests {
    use oxc_diagnostics::OxcDiagnostic;
    use oxc_span::Span;

    use crate::{Message, PossibleFixes};

    fn message_with_span(span: Span) -> Message {
        Message::new(
            OxcDiagnostic::error("test diagnostic")
                .with_label(span)
                .with_error_code("test-plugin", "test-rule"),
            PossibleFixes::None,
        )
    }

    #[test]
    fn ignore_fix_is_not_created_for_out_of_bounds_span() {
        let mut message = message_with_span(Span::new(1, 2));

        message.add_ignore_fix(0, "", None);

        assert!(message.fixes.is_empty());
    }

    #[test]
    fn ignore_fix_is_not_created_for_non_utf8_boundary_span() {
        let mut message = message_with_span(Span::new(1, 2));

        message.add_ignore_fix(0, "\u{e9}", None);

        assert!(message.fixes.is_empty());
    }

    #[test]
    fn disable_for_section_inserts_after_preamble() {
        for prefix in ["", "#!/usr/bin/env node\n", "#!/usr/bin/env node\r\n"] {
            let source = format!("{prefix}console.log('hello');");
            let fix = super::disable_for_this_section("no-console", 0, &source);

            assert_eq!(fix.content, "// oxlint-disable no-console\n", "{source:?}");
            assert_eq!(fix.span, Span::empty(prefix.len() as u32), "{source:?}");
        }
    }

    #[test]
    fn disable_for_section_in_embedded_script() {
        for (leading, expected) in [
            ("", "\n// oxlint-disable no-unused-vars\n"),
            ("\n", "// oxlint-disable no-unused-vars\n"),
            ("\r\n", "// oxlint-disable no-unused-vars\n"),
        ] {
            let prefix = "<template><div /></template>\n<script setup>";
            let section = format!("{leading}const x = 1;\n</script>");
            let fix =
                super::disable_for_this_section("no-unused-vars", prefix.len() as u32, &section);

            assert_eq!(fix.content, expected, "{section:?}");
            assert_eq!(fix.span, Span::empty(leading.len() as u32), "{section:?}");
        }
    }

    #[test]
    fn disable_for_section_vue_script_block_merges_existing_ignore_line() {
        let existing = "// oxlint-disable no-alert";
        let source = format!(
            "<template>\n</template>\n<script>\n{existing}\nconsole.log('hello');\n</script>"
        );
        let section_offset = source.find(existing).unwrap() as u32;
        let section_source_text = &source[section_offset as usize..];

        let fix =
            super::disable_for_this_section("no-console", section_offset, section_source_text);

        assert_eq!(fix.content, " no-console");
        assert_eq!(fix.span, Span::empty(26));
    }

    #[test]
    fn disable_for_this_line_preserves_leading_whitespace() {
        for (prefix, indent) in [
            ("", ""),
            ("", "  "),
            ("", "\t\t"),
            ("", "\t  \t"),
            ("function test() {\n", ""),
            ("function test() {\n", "\t"),
            ("function test() {\n", "    "),
            ("function test() {\n", "\t  \t  "),
            ("function test() {\r\n", "\t"),
            ("if (true) {\n\t\tif (nested) {\n", "\t\t\t"),
        ] {
            let source = format!("{prefix}{indent}console.log(  'hello'  );");
            let error = source.find("log").unwrap() as u32;
            let fix = super::disable_for_this_line("no-console", error, 0, &source);

            assert_eq!(
                fix.content,
                format!("{indent}// oxlint-disable-next-line no-console\n"),
                "{source:?}"
            );
            assert_eq!(fix.span, Span::empty(prefix.len() as u32), "{source:?}");
        }
    }

    #[test]
    fn disable_for_this_line_in_embedded_script() {
        for (leading, expected, offset) in [
            ("", "\n// oxlint-disable-next-line no-console\n", 0),
            ("\n", "// oxlint-disable-next-line no-console\n", 1),
            ("\n  ", "  // oxlint-disable-next-line no-console\n", 1),
            ("\r\n\t", "\t// oxlint-disable-next-line no-console\n", 2),
        ] {
            let section = format!("{leading}console.log('hello');\n</script>");
            let error = section.find("console").unwrap() as u32;
            let fix = super::disable_for_this_line(
                "no-console",
                error,
                "<script>".len() as u32,
                &section,
            );

            assert_eq!(fix.content, expected, "{section:?}");
            assert_eq!(fix.span, Span::empty(offset), "{section:?}");
        }
    }

    #[test]
    fn disable_for_this_line_section_offset_start() {
        // Test framework file where error is exactly at section offset
        let source = "<script>\nconsole.log('hello');\n</script>";
        let section_offset = 8; // At the \n after "<script>"
        let error_offset = 8; // Error exactly at section offset
        let section_source_text = &source[section_offset as usize..];
        let error_offset_in_section = error_offset - section_offset;
        let fix = super::disable_for_this_line(
            "no-console",
            error_offset_in_section,
            section_offset,
            section_source_text,
        );

        assert_eq!(fix.content, "// oxlint-disable-next-line no-console\n");
        assert_eq!(fix.span, Span::empty(1));
    }

    #[test]
    fn disable_for_this_line_with_shebang() {
        for prefix in ["#!/usr/bin/env node\n", "#!/usr/bin/env node\r\n"] {
            let source = format!("{prefix}console.log('hello');");
            let fix = super::disable_for_this_line("no-console", 0, 0, &source);

            assert_eq!(fix.content, "// oxlint-disable-next-line no-console\n", "{source:?}");
            assert_eq!(fix.span, Span::empty(prefix.len() as u32), "{source:?}");
        }
    }

    #[test]
    fn disable_for_this_line_merges_with_inline_disable_line_comment() {
        let existing = "// oxlint-disable-line no-alert";
        let source = format!("console.log('hello'); {existing}");
        let error_offset = source.find("console").unwrap() as u32;
        let insert_offset = source.find(existing).unwrap() as u32 + existing.len() as u32;

        let fix = super::disable_for_this_line("no-console", error_offset, 0, &source);

        assert_eq!(fix.content, " no-console");
        assert_eq!(fix.span, Span::empty(insert_offset));
    }

    #[test]
    fn disable_for_this_line_merges_inline_disable_line_before_description() {
        let existing = "// oxlint-disable-line no-alert -- reason";
        let source = format!("console.log('hello'); {existing}");
        let error_offset = source.find("console").unwrap() as u32;
        let insert_offset = source.find("--").unwrap() as u32;

        let fix = super::disable_for_this_line("no-console", error_offset, 0, &source);

        assert_eq!(fix.content, " no-console");
        assert_eq!(fix.span, Span::empty(insert_offset));
    }

    #[test]
    fn disable_for_this_line_merges_before_description() {
        for (directive, suffix) in [
            ("// oxlint-disable-next-line no-alert", ""),
            ("// eslint-disable-next-line no-alert", ""),
            ("// oxlint-disable-next-line no-alert ", "-- description"),
            ("// oxlint-disable-next-line no-alert\t", "-\treason"),
            ("// oxlint-disable-next-line no-alert", "-- reason"),
        ] {
            let source = format!("{directive}{suffix}\nconsole.log('hello');");
            let error = source.find("console").unwrap() as u32;
            let fix = super::disable_for_this_line("no-console", error, 0, &source);

            assert_eq!(fix.content, " no-console", "{source:?}");
            assert_eq!(fix.span, Span::empty(directive.len() as u32), "{source:?}");
        }
    }

    #[test]
    fn disable_for_this_section_merges_existing_directive() {
        for directive in ["// oxlint-disable no-alert", "// eslint-disable no-alert"] {
            let source = format!("{directive}\nconsole.log('hello');");
            let fix = super::disable_for_this_section("no-console", 0, &source);

            assert_eq!(fix.content, " no-console", "{source:?}");
            assert_eq!(fix.span, Span::empty(directive.len() as u32), "{source:?}");
        }
    }

    #[test]
    fn disable_for_this_line_does_not_merge_unrelated_comments() {
        for comment in
            ["// this is not a disable comment", "// oxlint-disable-next-line-foo no-alert"]
        {
            let source = format!("{comment}\nconsole.log('hello');");
            let error = source.find("console").unwrap() as u32;
            let fix = super::disable_for_this_line("no-console", error, 0, &source);

            assert_eq!(fix.content, "// oxlint-disable-next-line no-console\n", "{source:?}");
            assert_eq!(fix.span, Span::empty(error), "{source:?}");
        }
    }

    #[test]
    fn disable_for_this_section_does_not_merge_unrelated_comment() {
        let source = "// tslint:disable no-alert\nconsole.log('hello');";
        let fix = super::disable_for_this_section("no-console", 0, source);

        assert_eq!(fix.content, "// oxlint-disable no-console\n");
        assert_eq!(fix.span, Span::empty(0));
    }
}
