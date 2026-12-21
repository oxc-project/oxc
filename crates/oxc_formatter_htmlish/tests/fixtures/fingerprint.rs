//! What formatting must not change, as one string per document:
//! elements (name, attributes, end tag presence; names in any case where known ones print lowercase),
//! comments as written, a doctype in any case,
//! attribute values with their quote entities read back (a class list as its names, `srcset` as its URLs, `allow` as its directives),
//! and text as its words (whitespace runs may be re-flowed), except where whitespace is content:
//! `pre` as written, a `script` / `style` body as its lines (re-indented, blank ones at its ends dropped).

use std::{borrow::Cow, fmt::Write as _};

use cow_utils::CowUtils;

use oxc_htmlish_parser::ast::{
    AstroExpressionKind, AttributeKind, Interpolation, Namespace, NodeId, NodeKind, Quote, Root,
    SvelteTagKind,
};

/// `fold_names`: a `.html` file or a Vue file read as HTML, where known names print lowercase (DIVERGENCES.md#tag-name-case).
/// `sorted_root`: the root's children may print in another order (`svelteSortOrder`), so they compare as a sorted list,
/// a text as its words, which join the texts around a part taken out.
pub fn fingerprint(source: &str, root: &Root<'_>, fold_names: bool, sorted_root: bool) -> String {
    let mut out = String::new();
    if !sorted_root {
        walk(source, root, NodeId::DOCUMENT, Text::Words, fold_names, &mut out);
        return out;
    }
    let mut children: Vec<String> = root
        .children(NodeId::DOCUMENT)
        .flat_map(|(id, node)| {
            let mut child = String::new();
            walk_node(source, root, id, Text::Words, fold_names, &mut child);
            if matches!(node.kind, NodeKind::Text(_)) {
                child
                    .split(' ')
                    .filter(|word| !word.is_empty())
                    .map(|word| format!(" {word}"))
                    .collect()
            } else {
                vec![child]
            }
        })
        .filter(|child| !child.is_empty())
        .collect();
    children.sort_unstable();
    children.concat()
}

/// How a text keeps its whitespace.
#[derive(Clone, Copy)]
enum Text {
    Words,
    Lines,
    AsWritten,
}

fn walk(
    source: &str,
    root: &Root<'_>,
    parent: NodeId,
    text: Text,
    fold_names: bool,
    out: &mut String,
) {
    for (id, _) in root.children(parent) {
        walk_node(source, root, id, text, fold_names, out);
    }
}

fn walk_node(
    source: &str,
    root: &Root<'_>,
    id: NodeId,
    text: Text,
    fold_names: bool,
    out: &mut String,
) {
    let node = &root[id];
    match &node.kind {
        NodeKind::Element(el) => {
            let name = fold(el.name.slice(source), fold_names);
            write!(out, "<{name}").unwrap();
            for attribute in &el.attributes {
                let attribute_name = attribute.name.slice(source);
                // Astro's shorthand `{a}` reads as `a={a}` (`astroAllowShorthand` turns one into the other)
                if attribute.value.is_none()
                    && let Some(identifier) = attribute_name
                        .strip_prefix('{')
                        .and_then(|name| name.strip_suffix('}'))
                        .map(str::trim_ascii)
                        .filter(|name| {
                            name.bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
                        })
                {
                    write!(out, " {identifier}={identifier:?}").unwrap();
                    continue;
                }
                // Svelte's shorthands read as what they stand for (`svelteAllowShorthand` turns one into the other):
                // `a={a}` (or `a="{a}"`, `a={(a)}`, its parens dropped as `shorthand()` in `print/svelte/attribute.rs` drops them) as `{a}`, `bind:a={a}` as `bind:a`
                if let AttributeKind::Svelte(svelte) = &attribute.kind
                    && let [expression] = &svelte.expressions[..]
                    && attribute
                        .value
                        .is_some_and(|v| v.quote == Quote::Brace || expression.span == v.span)
                {
                    let mut code = expression.code.slice(source).trim();
                    while let Some(inner) = code.strip_prefix('(').and_then(|c| c.strip_suffix(')'))
                    {
                        code = inner.trim();
                    }
                    match &svelte.directive {
                        None if code == attribute_name => {
                            write!(out, " {code}={code:?}").unwrap();
                            continue;
                        }
                        Some(directive) if code == directive.name.slice(source) => {
                            write!(out, " {attribute_name}").unwrap();
                            continue;
                        }
                        _ => {}
                    }
                }
                // Svelte's braces print without the whitespace in them, a quoted value of one `{}` unquoted,
                // a text's `"` as `&quot;` in a value of text and `{}`
                if matches!(
                    attribute.kind,
                    AttributeKind::Svelte(_) | AttributeKind::SvelteBraced(_)
                ) {
                    let value = attribute.value.map_or(String::new(), |value| {
                        let written = value.span.slice(source).cow_replace("&quot;", "\"");
                        if value.quote == Quote::Brace {
                            format!("={{{written}}}")
                        } else {
                            format!("={written}")
                        }
                    });
                    write!(out, " {}", squeezed(&format!("{attribute_name}{value}"))).unwrap();
                    continue;
                }
                write!(out, " {}", fold(attribute_name, fold_names)).unwrap();
                let Some(value) = attribute.value else { continue };
                let value = value.span.slice(source).cow_replace("&quot;", "\"");
                let value = value.cow_replace("&apos;", "'");
                let is = |name: &str| attribute_name.eq_ignore_ascii_case(name);
                out.push('=');
                if is("class") {
                    for name in value.split_ascii_whitespace() {
                        write!(out, " {name:?}").unwrap();
                    }
                } else if is("srcset") {
                    // The URLs; descriptors are re-printed as numbers.
                    for candidate in value.split(',') {
                        if let Some(url) = candidate.split_ascii_whitespace().next() {
                            write!(out, " {url:?}").unwrap();
                        }
                    }
                } else if is("allow") {
                    for directive in value.split(';') {
                        let words: Vec<&str> = directive.split_ascii_whitespace().collect();
                        if !words.is_empty() {
                            write!(out, " {:?}", words.join(" ")).unwrap();
                        }
                    }
                } else {
                    write!(out, "{value:?}").unwrap();
                }
            }
            out.push('>');
            // The formatter's `pre_like` and `script_like`, restated rather than shared
            // so that the check stays independent of the code under test.
            let text = if el.namespace != Namespace::Svg
                && matches!(el.key, "pre" | "textarea" | "listing" | "plaintext" | "xmp")
            {
                Text::AsWritten
            } else if matches!(el.key, "script" | "style") {
                Text::Lines
            } else if el.attributes.iter().any(|a| a.name.slice(source) == "is:raw") {
                // Astro's raw text
                Text::AsWritten
            } else {
                text
            };
            walk(source, root, id, text, fold_names, out);
            if el.end_tag.is_some() {
                write!(out, "</{name}>").unwrap();
            }
        }
        NodeKind::Text(_) => {
            let value = node.span.slice(source);
            match text {
                Text::AsWritten => write!(out, "{value:?}").unwrap(),
                Text::Lines => {
                    for line in value.trim_ascii().lines() {
                        write!(out, "{:?}", line.trim_ascii()).unwrap();
                    }
                }
                Text::Words => {
                    for word in value.split_ascii_whitespace() {
                        write!(out, " {word}").unwrap();
                    }
                }
            }
        }
        NodeKind::ConditionalComment(comment) => {
            write!(out, "[cc {}]", words(comment.condition.slice(source))).unwrap();
            if comment.parsed {
                walk(source, root, id, text, fold_names, out);
            } else {
                write!(out, "{:?}", comment.content.slice(source)).unwrap();
            }
        }
        // The expression's tokens may be re-flowed until it is formatted.
        NodeKind::Interpolation(_) => {
            let expression = Interpolation::expression(root[id].span).slice(source);
            write!(out, "{{{{{}}}}}", words(expression)).unwrap();
        }
        NodeKind::AngularBlock(block) => {
            write!(out, "[@{}", words(block.name.slice(source))).unwrap();
            for parameter in &block.parameters {
                write!(out, " ({:?})", parameter.span.slice(source)).unwrap();
            }
            out.push('{');
            walk(source, root, id, text, fold_names, out);
            out.push_str(if block.close.is_some() { "}]" } else { "]" });
        }
        // Its head is formatted, its value prints as written with no dispatcher
        NodeKind::AngularLetDeclaration(declaration) => {
            let name = declaration.name.slice(source);
            write!(out, "[@let {name} = {:?}]", declaration.value.slice(source)).unwrap();
        }
        // Astro: no code but comments, which print trimmed
        NodeKind::AstroExpression(expression) if expression.kind == AstroExpressionKind::Empty => {
            write!(out, "{{{}}}", words(expression.code.slice(source))).unwrap();
        }
        // Astro: markup up to the `}`, laid out as markup, the code around it (comments) trimmed
        NodeKind::AstroExpression(expression) if expression.kind == AstroExpressionKind::Markup => {
            let mut at = expression.code.start;
            out.push('{');
            for (chunk, _) in root.children(id) {
                out.push_str(&words(&source[at as usize..root[chunk].span.start as usize]));
                walk(source, root, chunk, text, fold_names, out);
                at = root[chunk].span.end;
            }
            out.push_str(&words(&source[at as usize..expression.code.end as usize]));
            out.push('}');
        }
        // Svelte: its tags and branches' heads, whitespace aside (the code prints as written with no dispatcher)
        NodeKind::SvelteTag(tag) => {
            let code = tag.code.slice(source);
            let kind = match tag.kind {
                SvelteTagKind::Expression => "",
                SvelteTagKind::Html => "@html",
                SvelteTagKind::Render => "@render",
                SvelteTagKind::Debug => "@debug",
                SvelteTagKind::Const { .. } => "@const",
                SvelteTagKind::Declaration => "decl",
            };
            write!(out, "[{kind} {}]", squeezed(code.strip_suffix(';').unwrap_or(code))).unwrap();
        }
        NodeKind::SvelteBlock(block) => {
            write!(out, "[#{}", block.kind.name()).unwrap();
            walk(source, root, id, text, fold_names, out);
            out.push(']');
        }
        NodeKind::SvelteBranch(branch) => {
            write!(out, "({})", squeezed(branch.open.slice(source))).unwrap();
            walk(source, root, id, text, fold_names, out);
        }
        // HTML reads a doctype ASCII case-insensitively
        NodeKind::DocType(_) => {
            write!(out, "[{:?}]", words(&node.span.slice(source).cow_to_ascii_lowercase()))
                .unwrap();
        }
        _ => write!(out, "[{:?}]", node.span.slice(source)).unwrap(),
    }
}

/// `name`, ASCII-lowercased with `fold_names`.
fn fold(name: &str, fold_names: bool) -> Cow<'_, str> {
    if fold_names { name.cow_to_ascii_lowercase() } else { Cow::Borrowed(name) }
}

/// `text` without its whitespace.
fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// `text`'s words, one space apart.
fn words(text: &str) -> String {
    text.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}
