//! Elements whose content is written in another language: `<style type="text/css">`, `<script type="text/javascript">`,
//! and any element named after a Prettier parser (`<json>`, `<yaml>`, `<css>`, ...), formatted by the session's dispatcher.
//! What the dispatcher does not format prints as any other element does, as in the plugin.

use cow_utils::CowUtils;
use oxc_formatter_core::{
    builders::{dedent_to_root, group, hard_line_break, literal_line_break},
    dispatch_fragment_ir, write,
};
use oxc_xml_parser::ast::{ContentKinds, Element, NodeId, NodeKind};

use super::{XmlFormatter, format_once, format_with};

/// The parsers of Prettier 3.10's languages, which the plugin takes an element's name for.
const PARSERS: [&str; 25] = [
    "acorn",
    "angular",
    "babel",
    "babel-flow",
    "babel-ts",
    "css",
    "espree",
    "flow",
    "glimmer",
    "graphql",
    "html",
    "json",
    "json-stringify",
    "json5",
    "jsonc",
    "less",
    "lwc",
    "markdown",
    "mdx",
    "meriyah",
    "mjml",
    "scss",
    "typescript",
    "vue",
    "yaml",
];

/// The parser the plugin picks for `element` (its `getParser`), if its content is a plain text.
fn parser_of(source: &str, element: &Element<'_>, name: &str) -> Option<String> {
    // Only plain text, in one piece, is source code.
    if element.kinds != ContentKinds::TEXT {
        return None;
    }
    let mut parser = name.cow_to_lowercase().into_owned();
    if parser == "xml" {
        return None;
    }
    if (parser == "style" || parser == "script") && !element.attributes.is_empty() {
        // The first `type="text/..."` (double quotes only) names the parser.
        parser = element
            .attributes
            .iter()
            .filter(|attribute| attribute.name.span.slice(source) == "type")
            .find_map(|attribute| {
                let value = attribute.value.span.slice(source);
                (attribute.value.quote == oxc_xml_parser::ast::Quote::Double)
                    .then(|| value.strip_prefix("text/"))
                    .flatten()
                    .map(str::to_owned)
            })?;
    }
    if parser == "javascript" {
        parser = "babel".to_string();
    }
    PARSERS.contains(&parser.as_str()).then_some(parser)
}

/// The name the dispatcher knows a Prettier parser by.
fn language(parser: &str) -> &str {
    match parser {
        "babel" | "babel-flow" | "flow" | "acorn" | "espree" | "meriyah" => "js",
        "babel-ts" | "typescript" => "ts",
        other => other,
    }
}

/// Writes `<tag>`, the embedded content at the root column and `</tag>`; `false` when the element is not
/// embedded or the dispatcher leaves it to the layouts of other elements.
pub fn write_embedded<'a>(
    id: NodeId,
    name: &str,
    element: &Element<'_>,
    open_tag: &dyn oxc_formatter_core::Format<'a, crate::XmlFormatContext<'a>>,
    close_tag: &dyn oxc_formatter_core::Format<'a, crate::XmlFormatContext<'a>>,
    f: &mut XmlFormatter<'_, 'a>,
) -> bool {
    let root = f.context().root();
    let source = f.context().source();
    let Some(parser) = parser_of(source, element, name) else { return false };
    let Some((_, child)) = root.children(id).next() else { return false };
    let NodeKind::Text(_) = child.kind else { return false };
    let Some(ir) = dispatch_fragment_ir(f, language(&parser), child.span.slice(source), None)
    else {
        return false;
    };
    let embedded = format_once(|f| f.write_elements(ir));
    write!(
        f,
        group(&format_with(|f| {
            write!(f, [open_tag, literal_line_break(), dedent_to_root(&embedded)]);
            write!(f, [hard_line_break(), close_tag]);
        }))
    );
    true
}
