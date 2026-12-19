use rustc_hash::FxHashSet;

use oxc_ast::{
    AstKind,
    ast::{BindingPattern, Expression, FormalParameters, PropertyKey},
};
use oxc_semantic::{JSDoc, JSDocTag, Semantic};
use oxc_span::Span;

use crate::{AstNode, config::JSDocPluginSettings, context::LintContext};

pub const CUSTOM_SKIP_TAG_NAMES: [&str; 6] =
    ["abstract", "class", "constructor", "interface", "type", "virtual"];

pub fn should_ignore_as_custom_skip(jsdoc: &JSDoc) -> bool {
    jsdoc.tags().iter().any(|tag| CUSTOM_SKIP_TAG_NAMES.contains(&tag.kind.parsed()))
}

pub fn is_missing_special_tag<'a, 'b>(
    jsdoc_tags: impl IntoIterator<Item = &'b JSDocTag<'a>>,
    resolved_tag_name: &str,
) -> bool
where
    'a: 'b,
{
    jsdoc_tags.into_iter().all(|tag| tag.kind.parsed() != resolved_tag_name)
}

pub fn is_duplicated_special_tag<'a, 'b>(
    jsdoc_tags: impl IntoIterator<Item = &'b JSDocTag<'a>>,
    resolved_returns_tag_name: &str,
) -> Option<Span>
where
    'a: 'b,
{
    let mut returns_found = false;
    for tag in jsdoc_tags {
        if tag.kind.parsed() == resolved_returns_tag_name {
            if returns_found {
                return Some(tag.kind.span);
            }

            returns_found = true;
        }
    }

    None
}

/// Skips JSDoc continuation prefixes and leading whitespace.
pub fn first_jsdoc_content(mut text: &str) -> &str {
    loop {
        text = text.trim_start_matches(|c: char| c.is_whitespace() && c != '\n');
        let Some(next) = text.strip_prefix('\n') else { return text };
        text = next.trim_start_matches(|c: char| c.is_whitespace() && c != '\n');
        text = text.strip_prefix('*').unwrap_or(text);
    }
}

fn template_name_len(line: &str) -> usize {
    let mut brackets = 0u32;
    let mut previous = ' ';
    for (offset, ch) in line.char_indices() {
        match ch {
            '[' => brackets += 1,
            ']' => brackets = brackets.saturating_sub(1),
            c if brackets == 0
                && c.is_whitespace()
                && previous != ','
                && !previous.is_whitespace() =>
            {
                return offset;
            }
            _ => {}
        }
        previous = ch;
    }
    line.len()
}

fn has_inline_link(line: &str) -> bool {
    let mut rest = line;
    while let Some(index) = rest.find("{@link") {
        rest = &rest[index + "{@link".len()..];
        if rest.find('}').is_some_and(|end| end > 0) {
            return true;
        }
    }
    false
}

/// Returns the raw description after a tag's optional type and name, and whether it has a name.
/// Keeps the original spelling, spacing, and line prefixes so callers can fix the source.
pub fn jsdoc_tag_description<'a>(tag: &JSDocTag, ctx: &LintContext<'a>) -> Option<(&'a str, bool)> {
    let name = tag.kind.parsed();
    let body = ctx.source_range(tag.comment().span);
    let content = first_jsdoc_content(body);
    if content.is_empty() {
        return None;
    }
    let description_only = matches!(
        name,
        "default"
            | "defaultvalue"
            | "description"
            | "example"
            | "file"
            | "fileoverview"
            | "license"
            | "overview"
            | "summary"
    );
    let no_type = description_only || name == "see";
    let no_name = description_only
        || matches!(
            name,
            "access"
                | "author"
                | "exception"
                | "kind"
                | "return"
                | "returns"
                | "since"
                | "throws"
                | "version"
                | "variation"
        )
        || (name == "see" && body.lines().next().is_some_and(has_inline_link));

    let body_span = Span::new(tag.span.end - u32::try_from(content.len()).unwrap(), tag.span.end);
    let trimmed_tag = JSDocTag::new(tag.kind, content, body_span);
    let ty = (!no_type && content.starts_with('{')).then(|| trimmed_tag.r#type()).flatten();
    let has_type = ty.is_some();
    let rest = ty.map_or(body, |ty| ctx.source_range(Span::new(ty.span.end, tag.span.end)));
    let name_and_description = if has_type {
        first_jsdoc_content(rest)
    } else {
        rest.trim_start_matches(|c: char| c.is_whitespace() && c != '\n')
    };
    let first_line = name_and_description.split('\n').next().unwrap_or_default();
    let name_len = if no_name || first_line.trim().is_empty() {
        0
    } else if name == "template" {
        template_name_len(first_line)
    } else if let Some(end_quote) = first_line.strip_prefix('"').and_then(|line| line.find('"')) {
        end_quote + 2
    } else {
        let mut brackets = 0u32;
        first_line
            .char_indices()
            .find_map(|(index, ch)| {
                match ch {
                    '[' => brackets += 1,
                    ']' => brackets = brackets.saturating_sub(1),
                    c if brackets == 0 && c.is_whitespace() => return Some(index),
                    _ => {}
                }
                None
            })
            .unwrap_or(first_line.len())
    };
    Some((&name_and_description[name_len..], name_len > 0))
}

/// JSDoc is often attached on the parent node of a function.
///
/// ```js
/// /** VariableDeclaration > VariableDeclarator > FunctionExpression */
/// const foo = function() {}
///
/// /** VariableDeclaration > VariableDeclarator > ArrowFunctionExpression */
/// const bar = () => {},
///       /** VariableDeclarator > ArrowFunctionExpression */
///       baz = () => {};
///
/// /** MethodDefinition > FunctionExpression */
/// class X { qux() {} }
///
/// /** PropertyDefinition > ArrowFunctionExpression */
/// class Y { qux = () => {} }
/// ```
pub fn get_function_nearest_jsdoc_node<'a, 'b>(
    node: &'b AstNode<'a>,
    semantic: &'b Semantic<'a>,
) -> Option<&'b AstNode<'a>> {
    let mut current_node = node;
    let source_function_id = node.id();
    loop {
        if current_node.id() != source_function_id
            && matches!(
                current_node.kind(),
                AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)
            )
        {
            return None;
        }

        if semantic.jsdoc().get_all_by_node(semantic.nodes(), current_node).is_some() {
            return Some(current_node);
        }

        match current_node.kind() {
            // Do not apply object-level docs to functions nested in object literals.
            // e.g. `const x = /** ... */ { method(arg) {} }`
            AstKind::ObjectExpression(_) |
            AstKind::Program(_) => return None,
            AstKind::VariableDeclaration(_)
            | AstKind::MethodDefinition(_)
            | AstKind::PropertyDefinition(_)
            // /** This JSDoc should NOT found for `ArrowFunctionExpression` callback */
            // function outer() { inner(() => {}) }
            | AstKind::CallExpression(_)
            // /** This JSDoc should NOT found for `ArrowFunctionExpression` callback */
            // new Promise(() => {})
            | AstKind::NewExpression(_)
            // /** This JSDoc should NOT found for inner `Function` */
            // function outer() { return function inner() {} }
            | AstKind::ReturnStatement(_)
            => {
                // /** This JSDoc should NOT found for `VariableDeclaration` */
                // export const foo = () => {}
                let parent_node = semantic.nodes().parent_node(current_node.id());
                match parent_node.kind() {
                    AstKind::ExportDefaultDeclaration(_) | AstKind::ExportDeclaration(_) => return Some(parent_node),
                    _ => return None
                }
            },
            _ => current_node = semantic.nodes().parent_node(current_node.id()),
        }
    }
}

pub fn should_ignore_as_internal(jsdoc: &JSDoc, settings: &JSDocPluginSettings) -> bool {
    if settings.ignore_internal {
        let resolved_internal_tag_name = settings.resolve_tag_name("internal");

        for tag in jsdoc.tags() {
            if tag.kind.parsed() == resolved_internal_tag_name {
                return true;
            }
        }
    }

    false
}

pub fn should_ignore_as_private(jsdoc: &JSDoc, settings: &JSDocPluginSettings) -> bool {
    if settings.ignore_private {
        let resolved_private_tag_name = settings.resolve_tag_name("private");
        let resolved_access_tag_name = settings.resolve_tag_name("access");

        for tag in jsdoc.tags() {
            let tag_name = tag.kind.parsed();
            if tag_name == resolved_private_tag_name
                || tag_name == resolved_access_tag_name && tag.comment().parsed() == "private"
            {
                return true;
            }
        }
    }

    false
}

pub fn should_ignore_as_avoid(
    jsdoc: &JSDoc,
    settings: &JSDocPluginSettings,
    exempted_tag_names: &[String],
) -> bool {
    let mut ignore_tag_names =
        exempted_tag_names.iter().map(String::as_str).collect::<FxHashSet<_>>();
    if settings.ignore_replaces_docs {
        ignore_tag_names.insert(settings.resolve_tag_name("ignore"));
    }
    if settings.override_replaces_docs {
        ignore_tag_names.insert(settings.resolve_tag_name("override"));
    }
    if settings.augments_extends_replaces_docs {
        ignore_tag_names.insert(settings.resolve_tag_name("augments"));
        ignore_tag_names.insert(settings.resolve_tag_name("extends"));
    }
    if settings.implements_replaces_docs {
        ignore_tag_names.insert(settings.resolve_tag_name("implements"));
    }

    jsdoc.tags().iter().any(|tag| ignore_tag_names.contains(tag.kind.parsed()))
}

#[derive(Debug, Clone)]
pub struct Param {
    pub span: Span,
    pub name: String,
    /// Whether this is a rest *property* of an object destructuring pattern
    /// e.g. `extra` in `fn({ num, ...extra })`.
    ///
    /// Top-level rest parameters and array pattern rest elements are NOT rest
    /// properties: `eslint-plugin-jsdoc`'s `checkRestProperty` option (which
    /// gates only rest properties) does not apply to them, so they are always
    /// named and checked like other parameters.
    pub is_rest_property: bool,
}

#[derive(Debug, Clone)]
pub enum ParamKind {
    Single(Param),
    Nested(Vec<Param>),
}

pub fn collect_params(
    params: &FormalParameters,
    use_default_object_properties: bool,
) -> Vec<ParamKind> {
    // NOTE: Property level `is_rest_property` is implemented.
    //   - fn(a, { b1, ...b2 })
    //                 ^^^^^
    // But Object|Array level rest is not implemented
    //   - fn(a, ...{ b })
    //           ^^^^   ^
    // Tests are not covering these cases...
    fn get_param_name(
        pattern: &BindingPattern,
        is_rest_property: bool,
        use_default_object_properties: bool,
    ) -> ParamKind {
        match &pattern {
            BindingPattern::BindingIdentifier(ident) => ParamKind::Single(Param {
                span: ident.span,
                name: ident.name.to_string(),
                is_rest_property,
            }),
            BindingPattern::ObjectPattern(obj_pat) => {
                let mut collected = vec![];

                for prop in &obj_pat.properties {
                    let Some(name) = prop.key.name() else { continue };

                    match get_param_name(&prop.value, false, use_default_object_properties) {
                        ParamKind::Single(param) => {
                            collected.push(Param { name: name.display().to_string(), ..param });
                        }
                        ParamKind::Nested(params) => {
                            collected.push(Param {
                                span: prop.span,
                                name: name.display().to_string(),
                                is_rest_property: false,
                            });

                            for param in params {
                                collected.push(Param {
                                    name: format!("{}.{}", name.display(), param.name),
                                    ..param
                                });
                            }
                        }
                    }
                }

                if let Some(rest) = &obj_pat.rest {
                    match get_param_name(&rest.argument, true, use_default_object_properties) {
                        ParamKind::Single(param) => collected.push(param),
                        ParamKind::Nested(params) => collected.extend(params),
                    }
                }

                ParamKind::Nested(collected)
            }
            BindingPattern::ArrayPattern(arr_pat) => {
                let mut collected = vec![];

                for (idx, elm) in arr_pat.elements.iter().enumerate() {
                    let name = format!("\"{idx}\"");

                    if let Some(pat) = elm.as_binding_pattern() {
                        match get_param_name(pat, false, use_default_object_properties) {
                            ParamKind::Single(param) => collected.push(Param { name, ..param }),
                            ParamKind::Nested(params) => collected.extend(params),
                        }
                    }
                }

                if let Some(rest) = &arr_pat.rest {
                    match get_param_name(&rest.argument, false, use_default_object_properties) {
                        ParamKind::Single(param) => {
                            collected.push(Param {
                                name: format!("\"{}\"", arr_pat.elements.len()),
                                ..param
                            });
                        }
                        ParamKind::Nested(params) => collected.extend(params),
                    }
                }

                ParamKind::Nested(collected)
            }
            BindingPattern::AssignmentPattern(assign_pat) => match &assign_pat.right {
                Expression::Identifier(_) => {
                    get_param_name(&assign_pat.left, false, use_default_object_properties)
                }
                Expression::ObjectExpression(obj) if use_default_object_properties => {
                    let mut collected = match get_param_name(
                        &assign_pat.left,
                        false,
                        use_default_object_properties,
                    ) {
                        ParamKind::Single(param) => vec![param],
                        ParamKind::Nested(params) => params,
                    };

                    collected.extend(obj.properties.iter().filter_map(|prop| {
                        let PropertyKey::StaticIdentifier(ident) = prop.key()? else {
                            return None;
                        };

                        Some(Param {
                            name: ident.name.to_string(),
                            is_rest_property: false,
                            span: ident.span,
                        })
                    }));

                    ParamKind::Nested(collected)
                }
                _ => get_param_name(&assign_pat.left, false, use_default_object_properties),
            },
        }
    }

    let mut collected = params
        .items
        .iter()
        .map(|param| get_param_name(&param.pattern, false, use_default_object_properties))
        .collect::<Vec<_>>();

    if let Some(rest) = &params.rest {
        match get_param_name(&rest.rest.argument, false, use_default_object_properties) {
            ParamKind::Single(param) => collected.push(ParamKind::Single(param)),
            ParamKind::Nested(params) => collected.push(ParamKind::Nested(params)),
        }
    }

    collected
}
