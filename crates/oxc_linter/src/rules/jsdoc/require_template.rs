use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{ClassType, Declaration, ExportDefaultDeclarationKind, FunctionType},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, JSDocTag};
use oxc_span::{GetSpan, Span};

use crate::{
    config::JSDocPluginSettings,
    context::LintContext,
    rule::Rule,
    utils::{should_ignore_as_avoid, should_ignore_as_internal, should_ignore_as_private},
};

fn missing_template_diagnostic(name: &str, tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing @{tag_name} {name}"))
        .with_help(format!("Add a `@{tag_name} {name}` tag."))
        .with_label(span)
}

fn missing_separate_template_diagnostic(name: &str, tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing separate @{tag_name} for {name}"))
        .with_help(format!("Declare `@{tag_name} {name}` on a tag of its own."))
        .with_label(span)
}

fn unexpected_template_tag_diagnostic(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string()).with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireTemplate(Box<RequireTemplateConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireTemplateConfig {
    /// JSDoc tags (e.g. `["type"]`) whose presence on the block exempts it
    /// from requiring a `@template` tag. Setting it replaces the default.
    #[serde(default = "default_exempted_by")]
    exempted_by: Vec<String>,
    /// Require each `@template` tag to declare a single name,
    /// e.g. preventing `@template T, U, V`.
    require_separate_templates: bool,
}

impl Default for RequireTemplateConfig {
    fn default() -> Self {
        Self { exempted_by: default_exempted_by(), require_separate_templates: false }
    }
}

fn default_exempted_by() -> Vec<String> {
    vec!["inheritDoc".to_string(), "inheritdoc".to_string()]
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a `@template` tag for each type parameter used by the attached
    /// declaration (`class`, `function`, `declare function`, `interface` and
    /// `type` declarations, including `export` and `export default` wrappers),
    /// and for each single uppercase letter name used by the types of a
    /// `@typedef` / `@property` block or of a `@callback` / `@function` block
    /// (`@param` and `@returns` types).
    ///
    /// ### Why is this bad?
    ///
    /// Generic type parameters should be documented; JSDoc consumers (such as
    /// editors and documentation generators) cannot resolve a generic API
    /// without its `@template` declarations.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// /**
    ///  * Box.
    ///  */
    /// export type Box<T> = { value: T };
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// /**
    ///  * @template T
    ///  */
    /// export type Box<T> = { value: T };
    /// ```
    RequireTemplate,
    jsdoc,
    pedantic,
    pending,
    version = "next",
    config = RequireTemplateConfig,
    short_description = "Requires `@template` tags when type parameters are used.",
);

impl Rule for RequireTemplate {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let Some(value) = value.as_array().and_then(|arr| arr.first()) else {
            return Ok(Self::default());
        };
        serde_json::from_value(value.clone()).map(|config| Self(Box::new(config)))
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;

        // Type parameters of the declarations checked by this rule, keyed by
        // the position the JSDoc block is attached to (the start of the
        // declaration or of its `export` wrapper).
        let mut declaration_type_params: FxHashMap<u32, Vec<&str>> = FxHashMap::default();
        for node in ctx.nodes().iter() {
            if let Some(params) = checked_declaration_type_params(node.kind()) {
                declaration_type_params.insert(node.kind().span().start, params);
            }
        }

        // Map each JSDoc block to the position it is attached to
        // (`comment.attached_to`, the start of the following token).
        let mut attached_to_by_jsdoc: FxHashMap<u32, u32> = FxHashMap::default();
        for comment in ctx.semantic().comments().iter().filter(|comment| comment.is_jsdoc()) {
            // The JSDoc content span starts 3 bytes into the comment
            // (right after `/**`).
            attached_to_by_jsdoc.insert(comment.span.start + 3, comment.attached_to);
        }

        // Process blocks in source order for deterministic diagnostics.
        let mut jsdocs: Vec<&JSDoc> = ctx.jsdoc().iter_all().collect();
        jsdocs.sort_by_key(|jsdoc| jsdoc.span.start);

        for jsdoc in jsdocs {
            let type_params = attached_to_by_jsdoc
                .get(&jsdoc.span.start)
                .and_then(|attached_to| declaration_type_params.get(attached_to))
                .map(Vec::as_slice);
            self.check_jsdoc(jsdoc, ctx, settings, type_params);
        }
    }
}

impl RequireTemplate {
    fn check_jsdoc<'a>(
        &self,
        jsdoc: &JSDoc<'a>,
        ctx: &LintContext<'a>,
        settings: &JSDocPluginSettings,
        declaration_type_params: Option<&[&'a str]>,
    ) {
        let tags = jsdoc.tags();

        // Skip blocks covered by `exemptedBy`, the `*ReplacesDocs` settings,
        // `@internal` / `@private`, or a `@class` / `@constructor` tag.
        if should_ignore_as_avoid(jsdoc, settings, &self.0.exempted_by)
            || should_ignore_as_internal(jsdoc, settings)
            || should_ignore_as_private(jsdoc, settings)
            || tags.iter().any(|tag| matches!(tag.kind.parsed(), "class" | "constructor"))
        {
            return;
        }

        // When `settings.jsdoc.tagNamePreference` blocks the `template` tag,
        // report the tag itself and do nothing else for this block.
        if let Some(message) = settings.blocked_tag_message("template") {
            if let Some(tag) = tags.iter().find(|tag| tag.kind.parsed() == "template") {
                ctx.diagnostic(unexpected_template_tag_diagnostic(&message, tag.kind.span));
            }
            return;
        }

        let template_tag_name = settings.resolve_tag_name("template");
        let template_tags =
            tags.iter().filter(|tag| tag.kind.parsed() == template_tag_name).collect::<Vec<_>>();

        let mut template_names: Vec<&'a str> = vec![];
        for tag in &template_tags {
            for name in parse_template_tag_names(tag, ctx) {
                if !template_names.contains(&name) {
                    template_names.push(name);
                }
            }
        }

        if self.0.require_separate_templates {
            for tag in &template_tags {
                let names = parse_template_tag_names(tag, ctx);
                if let Some(&second_name) = names.get(1) {
                    ctx.diagnostic(missing_separate_template_diagnostic(
                        second_name,
                        template_tag_name,
                        tag.kind.span,
                    ));
                }
            }
        }

        // Blocks with `@callback` or `@function` require `@template` for the
        // names used in their `@param` and `@returns` types.
        let has_callback_or_function = tags.iter().any(|tag| {
            tag.kind.parsed() == settings.resolve_tag_name("callback")
                || tag.kind.parsed() == settings.resolve_tag_name("function")
        });
        if has_callback_or_function {
            let mut tags_to_check = tags
                .iter()
                .filter(|tag| tag.kind.parsed() == settings.resolve_tag_name("param"))
                .collect::<Vec<_>>();
            tags_to_check.extend(
                tags.iter().filter(|tag| tag.kind.parsed() == settings.resolve_tag_name("returns")),
            );
            check_used_type_names(&tags_to_check, &template_names, template_tag_name, ctx);
            return;
        }

        // Blocks with exactly one `@typedef` require `@template` for the names
        // used in its type and in the `@property` types.
        let typedef_tags =
            tags.iter().filter(|tag| tag.kind.parsed() == settings.resolve_tag_name("typedef"));
        if typedef_tags.count() == 1 {
            let mut tags_to_check = tags
                .iter()
                .filter(|tag| tag.kind.parsed() == settings.resolve_tag_name("typedef"))
                .collect::<Vec<_>>();
            tags_to_check.extend(
                tags.iter()
                    .filter(|tag| tag.kind.parsed() == settings.resolve_tag_name("property")),
            );
            check_used_type_names(&tags_to_check, &template_names, template_tag_name, ctx);
            return;
        }

        // All other blocks require `@template` for the type parameters of the
        // attached declaration, if any.
        let Some(type_params) = declaration_type_params else { return };
        // The JSDoc content span starts right after `/**`.
        let block_start = Span::new(jsdoc.span.start - 3, jsdoc.span.start);
        for &name in type_params {
            if !template_names.contains(&name) {
                ctx.diagnostic(missing_template_diagnostic(name, template_tag_name, block_start));
            }
        }
    }
}

/// Collects the type parameters of the declarations checked by this rule.
fn checked_declaration_type_params(kind: AstKind<'_>) -> Option<Vec<&str>> {
    #[inline]
    fn params<'a>(
        type_parameters: Option<&oxc_ast::ast::TSTypeParameterDeclaration<'a>>,
    ) -> Option<Vec<&'a str>> {
        Some(
            type_parameters?
                .params
                .iter()
                .map(|param| param.name.name.as_str())
                .collect::<Vec<_>>(),
        )
    }

    match kind {
        AstKind::Function(func)
            if matches!(
                func.r#type,
                FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction
            ) =>
        {
            params(func.type_parameters.as_deref())
        }
        AstKind::Class(class) if class.r#type == ClassType::ClassDeclaration => {
            params(class.type_parameters.as_deref())
        }
        AstKind::TSInterfaceDeclaration(declaration) => {
            params(declaration.type_parameters.as_deref())
        }
        AstKind::TSTypeAliasDeclaration(declaration) => {
            params(declaration.type_parameters.as_deref())
        }
        AstKind::ExportDeclaration(export) => match &export.declaration {
            Declaration::FunctionDeclaration(func)
                if matches!(
                    func.r#type,
                    FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction
                ) =>
            {
                params(func.type_parameters.as_deref())
            }
            Declaration::ClassDeclaration(class) => params(class.type_parameters.as_deref()),
            Declaration::TSInterfaceDeclaration(interface) => {
                params(interface.type_parameters.as_deref())
            }
            Declaration::TSTypeAliasDeclaration(alias) => params(alias.type_parameters.as_deref()),
            _ => None,
        },
        AstKind::ExportDefaultDeclaration(declaration) => match &declaration.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(func)
                if func.r#type == FunctionType::FunctionDeclaration =>
            {
                params(func.type_parameters.as_deref())
            }
            ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                params(class.type_parameters.as_deref())
            }
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(interface) => {
                params(interface.type_parameters.as_deref())
            }
            _ => None,
        },
        _ => None,
    }
}

/// Scans the types of `tags` and reports every single uppercase letter name
/// which is neither introduced by a type itself (mapped type keys, `infer`
/// names, arrow function type parameters) nor covered by a `@template` tag.
fn check_used_type_names(
    tags: &[&JSDocTag<'_>],
    template_names: &[&str],
    template_tag_name: &str,
    ctx: &LintContext,
) {
    // Compact the type strings up front so the scanned names can borrow from
    // them for the lifetime of this function.
    let type_strings = tags
        .iter()
        .filter_map(|tag| tag.r#type().map(|ty| compact_type(ty.parsed())))
        .collect::<Vec<_>>();
    let tag_spans = tags
        .iter()
        .filter(|tag| tag.r#type().is_some())
        .map(|tag| tag.kind.span)
        .collect::<Vec<_>>();

    // Single uppercase names used by the types, with the span of the first
    // tag using them, in first occurrence order.
    let mut used_names: Vec<(&str, Span)> = vec![];
    // Names introduced by the types themselves; they never require `@template`.
    let mut introduced_names: Vec<&str> = vec![];

    for (type_string, span) in type_strings.iter().zip(tag_spans.iter()) {
        let Ok((used, introduced)) = scan_type_names(type_string) else {
            // Types that fail to parse are ignored, like
            // `eslint-plugin-jsdoc`'s typescript mode does.
            continue;
        };
        for name in used {
            if !used_names.iter().any(|(known, _)| *known == name) {
                used_names.push((name, *span));
            }
        }
        for name in introduced {
            if !introduced_names.contains(&name) {
                introduced_names.push(name);
            }
        }
    }

    for (name, span) in used_names {
        if !template_names.contains(&name) && !introduced_names.contains(&name) {
            ctx.diagnostic(missing_template_diagnostic(name, template_tag_name, span));
        }
    }
}

/// Strips the `*` line leaders of a multiline JSDoc type and joins the lines,
/// matching how `eslint-plugin-jsdoc` feeds types to its type parser.
fn compact_type(r#type: &str) -> String {
    let mut result = String::with_capacity(r#type.len());
    for line in r#type.lines() {
        let trimmed = line.trim();
        let trimmed = trimmed.strip_prefix('*').map_or(trimmed, str::trim);
        if trimmed.is_empty() {
            continue;
        }
        if !result.is_empty() {
            result.push(' ');
        }
        result.push_str(trimmed);
    }
    result
}

/// Scans a JSDoc type string (typescript mode) for the names
/// `require-template` cares about.
///
/// Returns `(used, introduced)` where `used` are the bare single uppercase
/// letter names the type requires a `@template` for, and `introduced` are the
/// names bound by the type itself (mapped type keys, `infer` names, arrow
/// function type parameters). Returns `Err` for types which do not parse.
///
/// This mirrors the observable behavior of `eslint-plugin-jsdoc` v65
/// (`@es-joy/jsdoccomment` in typescript mode): generic type arguments like
/// `Array<T>` *do* require `@template T`, while constrained type parameters
/// (`Foo<T extends string>`), defaults (`Foo<T = string>`) and a few other
/// forms make the whole type unparseable, which skips the tag.
fn scan_type_names(r#type: &str) -> Result<(Vec<&str>, Vec<&str>), ()> {
    let bytes = r#type.as_bytes();

    let mut used: Vec<&str> = vec![];
    let mut introduced: Vec<&str> = vec![];

    // Bracket depths. `brace_angle_depths` holds the angle bracket depth at
    // which each `{` was entered, to tell object member separators (`,`
    // between `{a: T, b: U}`) apart from separators inside nested constructs
    // (like the `,` of `Map<x, T>` within `{a: Map<x, T>}`).
    let mut brace_angle_depths: Vec<u32> = vec![];
    let mut paren_depth: u32 = 0;
    let mut square_depth: u32 = 0;
    let mut angle_depth: u32 = 0;
    // Angle bracket regions, innermost last. `content_depth` is the angle
    // depth inside the region.
    let mut angle_regions: Vec<(u32, AngleRegionKind)> = vec![];
    // The previous meaningful byte (`0` at the start of the type).
    let mut prev: u8 = 0;
    // The previous identifier token, if any.
    let mut prev_ident: Option<&str> = None;

    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        match byte {
            b'{' => {
                if starts_with_spread(bytes, i + 1) {
                    // `{...T}` is unparseable in typescript mode.
                    return Err(());
                }
                brace_angle_depths.push(angle_depth);
                prev = b'{';
                prev_ident = None;
                i += 1;
            }
            b'}' => {
                brace_angle_depths.pop();
                prev = b'}';
                prev_ident = None;
                i += 1;
            }
            b'(' => {
                paren_depth += 1;
                prev = b'(';
                prev_ident = None;
                i += 1;
            }
            b')' => {
                paren_depth = paren_depth.saturating_sub(1);
                prev = b')';
                prev_ident = None;
                i += 1;
            }
            b'[' => {
                // `[K in ...]` binds a mapped type key and `[key: ...]` an
                // index signature key (or a labeled tuple element); the key
                // name is introduced by the type itself.
                if let Some((name, after, is_mapped)) = read_bracket_key(bytes, i + 1) {
                    if is_mapped && brace_angle_depths.is_empty() {
                        // A mapped type without its object braces
                        // (`[K in T]: V`) is unparseable in typescript mode.
                        return Err(());
                    }
                    introduced.push(name);
                    i = after;
                    prev = b'n';
                    prev_ident = None;
                    continue;
                }
                square_depth += 1;
                prev = b'[';
                prev_ident = None;
                i += 1;
            }
            b']' => {
                square_depth = square_depth.saturating_sub(1);
                prev = b']';
                prev_ident = None;
                i += 1;
            }
            b'<' => {
                if matches!(prev_ident, Some("function" | "new")) {
                    // `function<T>(): T` and `new <T>(): T` are unparseable.
                    return Err(());
                }
                let Some(close) = find_matching_angle(bytes, i) else {
                    return Err(());
                };
                let followed_by_paren =
                    bytes[close + 1..].iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'(');
                let kind = if followed_by_paren && prev_ident.is_none() {
                    // `<T>(x: T) => T` declares type parameters.
                    AngleRegionKind::TypeParameters
                } else {
                    if prev_ident.is_some() && followed_by_paren {
                        // `Foo<T>(x) => y` is unparseable.
                        return Err(());
                    }
                    AngleRegionKind::Generic
                };
                angle_depth += 1;
                angle_regions.push((angle_depth, kind));
                prev = b'<';
                prev_ident = None;
                i += 1;
            }
            b'>' => {
                angle_depth = angle_depth.saturating_sub(1);
                if angle_regions.last().is_some_and(|(depth, _)| *depth == angle_depth + 1) {
                    angle_regions.pop();
                }
                prev = b'>';
                prev_ident = None;
                i += 1;
            }
            b'=' => {
                if bytes.get(i + 1) == Some(&b'>') {
                    // Arrow: `=>`, its `>` does not close a `<` region.
                    prev = b'>';
                    prev_ident = None;
                    i += 2;
                } else {
                    // Type parameter defaults (`Foo<T = string>`) are
                    // unparseable in typescript mode.
                    return Err(());
                }
            }
            b'"' | b'\'' => {
                i = skip_string(bytes, i, byte);
                prev = b'"';
                prev_ident = None;
            }
            b'`' => {
                let mut j = i + 1;
                let mut valid = true;
                while j < bytes.len() {
                    match bytes[j] {
                        b'`' => {
                            j += 1;
                            break;
                        }
                        b'$' if bytes.get(j + 1) == Some(&b'{') => {
                            // `${...}` interpolations contain types whose
                            // names are scanned as well.
                            let Some(close) = find_matching_brace(bytes, j + 1) else {
                                return Err(());
                            };
                            let inner = &r#type[j + 2..close];
                            let Ok((inner_used, inner_introduced)) = scan_type_names(inner) else {
                                valid = false;
                                break;
                            };
                            for name in inner_used {
                                if !used.contains(&name) {
                                    used.push(name);
                                }
                            }
                            for name in inner_introduced {
                                if !introduced.contains(&name) {
                                    introduced.push(name);
                                }
                            }
                            j = close + 1;
                        }
                        _ => j += 1,
                    }
                }
                if !valid {
                    return Err(());
                }
                i = j;
                prev = b'`';
                prev_ident = None;
            }
            byte if byte.is_ascii_whitespace() => {
                i += 1;
            }
            byte if is_identifier_byte(byte) => {
                let start = i;
                i += 1;
                while i < bytes.len() && is_identifier_byte(bytes[i]) {
                    i += 1;
                }
                let name = &r#type[start..i];

                // Special name paths (`module:foo`, `external:Bar`, ...) are
                // not type names; only their generic arguments are scanned.
                if matches!(name, "module" | "external" | "event" | "package")
                    && bytes[i..].iter().find(|b| !b.is_ascii_whitespace()) == Some(&b':')
                {
                    i = skip_name_path(bytes, i);
                    prev = b':';
                    prev_ident = None;
                    continue;
                }

                // `infer X` binds the name itself.
                if name == "infer" {
                    if let Some(next) = peek_identifier(r#type, i) {
                        introduced.push(next.0);
                        i = next.1;
                    }
                    prev = b'n';
                    prev_ident = None;
                    continue;
                }

                // Object member keys (`{T}`, `{T: string}`, `{a: T, U: V}`)
                // are introduced by the type itself.
                if !brace_angle_depths.is_empty()
                    && paren_depth == 0
                    && square_depth == 0
                    && angle_depth == *brace_angle_depths.last().expect("checked non-empty")
                    && matches!(prev, b'{' | b',')
                {
                    introduced.push(name);
                    prev = b'n';
                    prev_ident = Some(name);
                    continue;
                }

                // Names declared by an arrow function type's own type
                // parameters, e.g. the `T` of `<T>(x: T) => T`.
                if let Some((content_depth, AngleRegionKind::TypeParameters)) = angle_regions.last()
                    && angle_depth == *content_depth
                    && matches!(prev, b'<' | b',')
                {
                    introduced.push(name);
                    prev = b'n';
                    prev_ident = Some(name);
                    continue;
                }

                // `name extends ...` is only parseable as a conditional type,
                // e.g. `T extends U ? V : W`; otherwise the type is
                // unparseable.
                if peek_word(r#type, i) == Some("extends") {
                    let after = skip_word(bytes, i);
                    if !extends_conditional(bytes, after) {
                        return Err(());
                    }
                }

                if name.len() == 1 && byte.is_ascii_uppercase() && !used.contains(&name) {
                    used.push(name);
                }

                prev = b'n';
                prev_ident = Some(name);
            }
            _ => {
                prev = byte;
                prev_ident = None;
                i += 1;
            }
        }
    }

    if !angle_regions.is_empty() || !brace_angle_depths.is_empty() {
        // Unclosed `<` or `{` region: unparseable.
        return Err(());
    }

    Ok((used, introduced))
}

#[derive(Clone, Copy, PartialEq)]
enum AngleRegionKind {
    /// `<T>(x: T) => T`: the names are type parameters of the type itself.
    TypeParameters,
    /// `Array<T>`: generic type arguments, whose names are used.
    Generic,
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || !byte.is_ascii()
}

/// Whether `bytes[from..]` starts with the spread `...` (ignoring whitespace).
fn starts_with_spread(bytes: &[u8], from: usize) -> bool {
    bytes[from..].iter().find(|b| !b.is_ascii_whitespace()).is_some_and(|b| b == &b'.')
        && bytes[from..].iter().skip_while(|b| b.is_ascii_whitespace()).nth(1) == Some(&b'.')
        && bytes[from..].iter().skip_while(|b| b.is_ascii_whitespace()).nth(2) == Some(&b'.')
}

/// For a bracketed member starting with `[`, reads a mapped type key
/// (`[K in ...]`) or an index signature key / labeled tuple element
/// (`[key: ...]`).
///
/// Returns the key name, the offset just after it, and whether it is a
/// mapped type key, or `None` when the bracket does not introduce a name
/// (e.g. a tuple like `{a: [T, U]}`).
fn read_bracket_key(bytes: &[u8], from: usize) -> Option<(&str, usize, bool)> {
    let rest = &bytes[from..];
    let offset = rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
    let start = offset;
    let mut end = start;
    while end < rest.len() && is_identifier_byte(rest[end]) {
        end += 1;
    }
    if end == start {
        return None;
    }
    let name = std::str::from_utf8(&rest[start..end]).ok()?;
    let after = from + end;
    let rest = &bytes[after..];
    let offset = rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
    let after_name = after + offset;

    if bytes[after_name..].starts_with(b"in")
        && !is_identifier_byte(*bytes.get(after_name + 2).unwrap_or(&b' '))
    {
        // Mapped type key. `{[K in T as U]: V}` is unparseable.
        let bracket_end = find_matching_bracket(bytes, from - 1)?;
        if contains_word(bytes, after_name + 2, bracket_end, "as") {
            return None;
        }
        return Some((name, after, true));
    }
    if bytes.get(after_name) == Some(&b':') {
        // Index signature key or labeled tuple element.
        return Some((name, after, false));
    }
    None
}

/// Returns the offset of the `>` matching the `<` at `open`.
fn find_matching_angle(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'<' => depth += 1,
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'=' if bytes.get(i + 1) == Some(&b'>') => {
                // `=>` does not close a region.
                i += 1;
            }
            b'"' | b'\'' | b'`' => {
                i = skip_string(bytes, i, bytes[i]);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Returns the offset of the `}` matching the `{` at `open`.
fn find_matching_brace(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Returns the offset of the `]` matching the `[` at `open`.
fn find_matching_bracket(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Whether the range contains `word` as a standalone word.
fn contains_word(bytes: &[u8], from: usize, to: usize, word: &str) -> bool {
    let word = word.as_bytes();
    let mut i = from;
    while i + word.len() <= to {
        if &bytes[i..i + word.len()] == word
            && !is_identifier_byte(bytes.get(i.wrapping_sub(1)).copied().unwrap_or(b' '))
            && !is_identifier_byte(bytes.get(i + word.len()).copied().unwrap_or(b' '))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Skips a string literal starting at the quote `byte` at `from`.
fn skip_string(bytes: &[u8], from: usize, byte: u8) -> usize {
    let mut i = from + 1;
    while i < bytes.len() {
        if bytes[i] == byte {
            return i + 1;
        }
        if bytes[i] == b'\\' {
            i += 1;
        }
        i += 1;
    }
    bytes.len()
}

/// Skips a special name path like `foo.Bar` after `module:`.
fn skip_name_path(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    // Skip to the `:`.
    while i < bytes.len() && bytes[i] != b':' {
        i += 1;
    }
    // Skip the path itself.
    while i < bytes.len()
        && !bytes[i].is_ascii_whitespace()
        && bytes[i] != b'<'
        && !matches!(bytes[i], b'|' | b'&' | b',' | b')' | b'}' | b']' | b'>')
    {
        i += 1;
    }
    i
}

/// Reads the identifier starting at or after `from` (skipping whitespace).
fn peek_identifier(source: &str, from: usize) -> Option<(&str, usize)> {
    let bytes = source.as_bytes();
    let mut i = from + bytes[from..].iter().take_while(|b| b.is_ascii_whitespace()).count();
    let start = i;
    while i < bytes.len() && is_identifier_byte(bytes[i]) {
        i += 1;
    }
    if start == i {
        return None;
    }
    Some((&source[start..i], i))
}

/// Reads the word starting at `from` (skipping whitespace).
fn peek_word(source: &str, from: usize) -> Option<&str> {
    let bytes = source.as_bytes();
    let mut i = from + bytes[from..].iter().take_while(|b| b.is_ascii_whitespace()).count();
    let start = i;
    while i < bytes.len() && is_identifier_byte(bytes[i]) {
        i += 1;
    }
    if start == i {
        return None;
    }
    let word = &source[start..i];
    // Only a word, not a qualified name like `foo.extends`.
    (i >= bytes.len() || !is_identifier_byte(bytes[i])).then_some(word)
}

/// Returns the offset just after the first word in `bytes[from..]`.
fn skip_word(bytes: &[u8], from: usize) -> usize {
    let mut i = from + bytes[from..].iter().take_while(|b| b.is_ascii_whitespace()).count();
    while i < bytes.len() && is_identifier_byte(bytes[i]) {
        i += 1;
    }
    i
}

/// Whether `T extends ...` (starting just after `extends`) is a conditional
/// type, i.e. its constraint is followed by `?`. Otherwise the type is
/// unparseable in typescript mode.
fn extends_conditional(bytes: &[u8], from: usize) -> bool {
    let mut depth: i32 = 0;
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'<' | b'{' | b'(' | b'[' => depth += 1,
            b'>' | b'}' | b')' | b']' => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            b'?' if depth == 0 => return true,
            b',' | b'|' | b'&' if depth == 0 => return false,
            b'=' if bytes.get(i + 1) == Some(&b'>') => {
                i += 1;
            }
            b'"' | b'\'' | b'`' => {
                i = skip_string(bytes, i, bytes[i]);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// Parses the names declared by a `@template` tag, e.g. `T` and `U` for
/// `@template T, U`, `T` for `@template {string} [T=string]`.
///
/// Mirrors `eslint-plugin-jsdoc`'s `@template` name tokenizer and
/// `parseClosureTemplateTag`.
fn parse_template_tag_names<'a>(tag: &JSDocTag<'a>, ctx: &LintContext<'a>) -> Vec<&'a str> {
    let Some(name_area) = template_tag_name_area(tag, ctx) else { return vec![] };

    // Split on top level commas. Square brackets do not nest, matching
    // `splitTopLevelCommas`: `[T=string, U=number]` declares two names.
    let mut names: Vec<&'a str> = vec![];
    let mut depth: u32 = 0;
    let mut start = 0;
    for (i, byte) in name_area.bytes().enumerate() {
        match byte {
            b'<' | b'{' | b'(' => depth += 1,
            b'>' | b'}' | b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                names.push(&name_area[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    names.push(&name_area[start..]);

    // Trim, and strip a default like `[T=string]` down to `T`.
    names
        .iter()
        .map(|name| match name.find('=') {
            Some(eq) => name[..eq].trim_start_matches('[').trim(),
            None => name.trim(),
        })
        .collect()
}

/// Extracts the raw name area of a `@template` tag, i.e. the first line of
/// its body without a leading `{...}` type.
///
/// Mirrors `@es-joy/jsdoccomment`'s `@template` name tokenizer, which lets
/// spaces after commas be part of the name (`@template T, U`) but cuts before
/// other whitespace (`@template T - description`).
fn template_tag_name_area<'a>(tag: &JSDocTag<'a>, ctx: &LintContext<'a>) -> Option<&'a str> {
    let body = ctx.source_range(Span::new(tag.kind.span.end, tag.span.end));
    // Only the tag's first line can hold the name.
    let first_line = body.split('\n').next().unwrap_or(body);
    let mut rest = first_line.trim();

    // Closure form: `@template {string} T`.
    if rest.starts_with('{') {
        let bytes = rest.as_bytes();
        let mut depth = 0usize;
        let mut close = None;
        for (i, byte) in bytes.iter().enumerate() {
            match byte {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = close.map(|close| rest[close + 1..].trim_start())?;
    }
    if rest.is_empty() {
        return None;
    }

    let bytes = rest.as_bytes();
    // Cut before the first whitespace not preceded by whitespace or a comma.
    // With a leading `[...]`, the search starts after the closing bracket so
    // that `[T=string, U=number]` stays a single name area.
    let search_from =
        if rest.starts_with('[') { find_matching_bracket(bytes, 0).unwrap_or(0) } else { 0 };
    for i in (search_from + 1).max(1)..bytes.len() {
        if bytes[i].is_ascii_whitespace()
            && !bytes[i - 1].is_ascii_whitespace()
            && bytes[i - 1] != b','
        {
            return Some(&rest[..i]);
        }
    }
    Some(rest)
}

#[test]
fn test() {
    use crate::tester::Tester;
    let pass = vec![
        ("
                    /**
                     * @template D
                     * @template V
                     */
                    export type Pairs<D, V> = [D, V | undefined];
                  ", None, None),
        ("
                    /**
                     * @template D
                     * @template V
                     * @typedef {[D, V | undefined]} Pairs
                     */
                  ", None, None),
        ("
                    /**
                     * @template D, U, V
                     */
                    export type Extras<D, U, V> = [D, U, V | undefined];
                  ", None, None),
        ("
                    /**
                     * @template D, U, V
                     * @typedef {[D, U, V | undefined]} Extras
                     */
                  ", None, None),
        ("
                    /**
                     * @typedef {[D, U, V | undefined]} Extras
                     * @typedef {[D, U, V | undefined]} Extras
                     */
                  ", None, None),
        ("
                    /**
                     * @typedef Foo
                     * @prop {string} bar
                     */
                  ", None, None),
        ("
                    /**
                     * @template D
                     * @template V
                     * @typedef {object} Pairs
                     * @property {D} foo
                     * @property {V} bar
                     */
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    export interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    export default interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    export function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ", None, None),
        ("
                    /**
                     * @template Type
                     */
                    export default function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ", None, None),
        ("
                    /**
                     * @template NumType
                     */
                    class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ", None, None),
        ("
                    /**
                     * @template NumType
                     */
                    export class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ", None, None),
        ("
                    /**
                     * @template NumType
                     */
                    export default class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ", None, None),
        ("
                    /**
                     * @template NumType
                     */
                    export default class <NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ", None, None),
        ("
                    /**
                     * @callback
                     * @template D
                     * @template V
                     * @param {[D, V | undefined]} someParam
                     */
                  ", None, None),
        ("
                    /**
                     * @callback
                     * @template D
                     * @template V
                     * @returns {[D, V | undefined]}
                     */
                  ", None, None),
        ("
                    /**
                     * @callback
                     * @returns {[Something | undefined]}
                     */
                  ", None, None),
        ("
                    /**
                     * @template {string | Buffer} [T=string, U=number]
                     * @typedef {object} Dirent
                     * @property {T} name name
                     * @property {U} aNumber number
                     * @property {string} parentPath path
                     */
                  ", None, None),
        ("
                    /**
                     * @type {Something}
                     */
                    type Pairs<D, V> = [D, V | undefined];
                  ", Some(serde_json::json!([{ "exemptedBy": [ "type", ], }, ])), None),
        ("
                    /**
                     * @inheritdoc
                     * @typedef {[D, V | undefined]} Pairs
                     */
                  ", Some(serde_json::json!([{ "exemptedBy": [ "inheritdoc", ], }, ])), None),
        ("
                    /**
                     * Test interface for type definitions.
                     *
                     * @typeParam Foo - dummy type param
                     */
                    export interface Test<Foo extends string> {
                      /**
                       *
                       */
                      bar: Foo;
                    }
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "template": "typeParam", }, }, } }))),
        ("
                    /**
                     * @template T
                     * @typedef {T extends Record<string, Record<string, infer F>> ? F : never} ExtractFunction
                     */
                  ", None, None),
        (r#"
                    /**
                     *
                     */
                    export interface CodeGenerationResultData extends Omit<Map<string, any>, "get" | "set" | "has" | "delete"> {
                        /**
                         *
                         */
                        get<K extends string>(key: K): CodeGenValue<K> | undefined;

                        set<K extends string>(key: K, value: CodeGenValue<K>): this;

                        has<K extends string>(key: K): boolean;

                        delete<K extends string>(key: K): boolean;
                    }
                  "#, None, None),
        (r#"
                    /**
                     * @typedef {object} CodeGenMapOverloads
                     * @property {<K extends string>(key: K) => CodeGenValue<K> | undefined} get
                     * @property {<K extends string>(key: K, value: CodeGenValue<K>) => CodeGenerationResultData} set
                     * @property {<K extends string>(key: K) => boolean} has
                     * @property {<K extends string>(key: K) => boolean} delete
                     */

                    /**
                     * @typedef {Omit<Map<string, any>, "get" | "set" | "has" | "delete"> & CodeGenMapOverloads} CodeGenerationResultData
                     */
                  "#, None, None),
        ("
                    /**
                     * @template T
                     * @typedef {{[K in keyof T]: Array<K>}} KeyLists
                     */
                  ", None, None),
        ("
                    /**
                     * @template {string} Events
                     * @typedef {{[K in Events]: `on${K}`}} Handlers
                     */
                  ", None, None),
        // Generic type arguments are *used* names, so `@template T` covers them.
        ("
                    /**
                     * @template T
                     * @callback
                     * @param {Array<T>} a
                     */
                  ", None, None),
        // Object keys are introduced by the type itself.
        ("
                    /**
                     * @callback
                     * @param {{T: string, U: string}} a
                     */
                  ", None, None),
        // A blocked `@template` tag with no `@template` on the block is silently skipped.
        ("
                    /**
                     * @callback
                     * @param {{[K in T]: V}} a
                     */
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "template": false, "message": "blocked template" } } } }))),
        // Arrow function type parameters are introduced by the type itself.
        ("
                    /**
                     * @callback
                     * @param {<T, U>(x: T, y: U) => [T, U]} a
                     */
                  ", None, None),
        // Types that do not parse are ignored.
        ("
                    /**
                     * @callback
                     * @param {Foo<T extends string>} a
                     */
                  ", None, None),
        // A mapped type without its object braces does not parse; the tag is ignored.
        ("
                    /**
                     * @typedef {[K in keyof T]: Array<K>} Mapped
                     */
                  ", None, None),
        // Blocks attached to class methods are not checked.
        ("
                    class C {
                      /**
                       *
                       */
                      method<T>(x: T): T {
                        return x;
                      }
                    }
                  ", None, None),
    ];

    let fail = vec![
        (
            "
                    /**
                     *
                     */
                    type Pairs<D, V> = [D, V | undefined];
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export type Pairs<D, V> = [D, V | undefined];
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @typedef {[D, V | undefined]} Pairs
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @typedef {[D, V | undefined]} Pairs
                     */
                  ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "permissive", }, } })),
        ),
        (
            "
                    /**
                     * @template D, U
                     */
                    export type Extras<D, U, V> = [D, U, V | undefined];
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @template D, U
                     * @typedef {[D, U, V | undefined]} Extras
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @template D, V
                     */
                    export type Pairs<D, V> = [D, V | undefined];
                  ",
            Some(serde_json::json!([ { "requireSeparateTemplates": true, }, ])),
            None,
        ),
        (
            "
                    /**
                     * @template D, V
                     * @typedef {[D, V | undefined]} Pairs
                     */
                  ",
            Some(serde_json::json!([ { "requireSeparateTemplates": true, }, ])),
            None,
        ),
        (
            "
                    /**
                     * @template A, B, C
                     */
                    export type Bag<A, B, C> = [A, B, C];
                  ",
            Some(serde_json::json!([ { "requireSeparateTemplates": true, }, ])),
            None,
        ),
        (
            "
                    /**
                     * @template X
                     * @typedef {object} Pairs
                     * @property {D} foo
                     * @property {X} bar
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export default interface GenericIdentityFn<Type> {
                      (arg: Type): Type;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export default function identity<Type>(arg: Type): Type {
                      return arg;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export default class GenericNumber<NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     *
                     */
                    export default class <NumType> {
                      zeroValue: NumType;
                      add: (x: NumType, y: NumType) => NumType;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @callback
                     * @param {[D, V | undefined]} someParam
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @callback
                     * @returns {[D, V | undefined]}
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @param bar
                     * @param baz
                     * @returns
                     */
                    function foo<T>(bar: T, baz: number): T;
                    function foo<T>(bar: T, baz: boolean): T;
                    function foo<T>(bar: T, baz: number | boolean): T {
                      return bar;
                    }
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @template
                     */
                  ",
            None,
            Some(
                serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "template": false, }, }, } }),
            ),
        ),
        (
            // Generic type arguments require `@template` for their names.
            "
                    /**
                     * @callback
                     * @param {Array<T>} a
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @callback
                     * @param {{a: [T, U]}} a
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @callback
                     * @param {function(T): U} a
                     */
                  ",
            None,
            None,
        ),
        (
            "
                    /**
                     * @typedef {{[K in keyof T]: Array<K>}} Mapped
                     */
                  ",
            None,
            None,
        ),
        (
            // Mapped type keys are introduced by the type itself, but the
            // constraint names still require a `@template`.
            "
                    /**
                     * @callback
                     * @param {{[K in T]: V}} a
                     */
                  ",
            None,
            None,
        ),
        (
            // Exempted tags must be present on the block itself.
            "
                    /**
                     * @inheritdoc
                     */
                    function foo<T>(x: T): T {
                      return x;
                    }
                  ",
            Some(serde_json::json!([{ "exemptedBy": [], }, ])),
            None,
        ),
    ];

    Tester::new(RequireTemplate::NAME, RequireTemplate::PLUGIN, pass, fail).test_and_snapshot();
}
