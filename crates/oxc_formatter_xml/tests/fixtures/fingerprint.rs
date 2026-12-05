//! What formatting must not change, as one string per document:
//! elements (name, attributes by name with their quote entities read back),
//! comments, processing instructions, CDATA and references as written,
//! the declaration and doctype without whitespace, and text as its words.

use std::fmt::Write as _;

use cow_utils::CowUtils;
use oxc_xml_parser::ast::{NodeId, NodeKind, Root};

pub fn fingerprint(source: &str, root: &Root<'_>) -> String {
    let mut out = String::new();
    walk(source, root, NodeId::DOCUMENT, &mut out);
    out
}

fn walk(source: &str, root: &Root<'_>, parent: NodeId, out: &mut String) {
    for (id, node) in root.children(parent) {
        let written = node.span.slice(source);
        match &node.kind {
            NodeKind::Element(el) => {
                write!(out, "<{}", el.name.span.slice(source)).unwrap();
                // Sorting attributes is an option, so compare them by name.
                let mut attributes: Vec<_> = el
                    .attributes
                    .iter()
                    .map(|a| {
                        let value = a.value.span.slice(source).cow_replace("&quot;", "\"");
                        let value = value.cow_replace("&apos;", "'");
                        format!(" {}={value:?}", a.name.span.slice(source))
                    })
                    .collect();
                attributes.sort();
                out.extend(attributes);
                out.push('>');
                walk(source, root, id, out);
                out.push_str("</>");
            }
            NodeKind::Text(text) => {
                for word in text.content.slice(source).split_ascii_whitespace() {
                    write!(out, "{word:?} ").unwrap();
                }
            }
            NodeKind::XmlDeclaration(_) | NodeKind::DocType(_) => {
                out.extend(written.split_ascii_whitespace());
                out.push('\n');
            }
            NodeKind::Document => {}
            _ => write!(out, "{written:?} ").unwrap(),
        }
    }
}
