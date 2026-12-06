//! The document: XML declaration, doctype, comments, processing instructions and the root element,
//! one per line in source order.

use oxc_formatter_core::{
    builders::{
        group, hard_line_break, if_group_fits_on_line, indent, soft_line_break,
        soft_line_break_or_space, text, token,
    },
    write,
};
use oxc_xml_parser::ast::{DocType, ExternalId, ExternalIdKind, Literal, NodeId, NodeKind, Quote};

use super::{XmlFormatter, attribute::write_attribute, element::write_element, format_with};

pub fn write_document(f: &mut XmlFormatter<'_, '_>) {
    let root = f.context().root();
    let source = f.context().source();
    for (index, (id, node)) in root.children(NodeId::DOCUMENT).enumerate() {
        if index > 0 {
            write!(f, hard_line_break());
        }
        match &node.kind {
            NodeKind::XmlDeclaration(declaration) => {
                // `<?xml` and the one whitespace character after it are one token.
                let open = &source[node.span.start as usize..node.span.start as usize + 6];
                let separator = f.options().self_closing_space;
                write!(
                    f,
                    group(&format_with(|f| {
                        write_declaration_open(open, f);
                        write!(
                            f,
                            indent(&format_with(|f| {
                                write!(f, soft_line_break());
                                for (i, attribute) in declaration.attributes.iter().enumerate() {
                                    if i > 0 {
                                        write!(f, soft_line_break_or_space());
                                    }
                                    write_attribute(attribute, f);
                                }
                            }))
                        );
                        if separator {
                            write!(f, soft_line_break_or_space());
                        } else {
                            write!(f, soft_line_break());
                        }
                        write!(f, token("?>"));
                    }))
                );
            }
            NodeKind::DocType(doctype) => write_doctype(doctype, f),
            NodeKind::Element(_) => write_element(id, f),
            // Comments and processing instructions print as written.
            _ => write!(f, text(node.span.slice(source)).without_expand_parent()),
        }
    }
}

/// A quoted literal as written.
fn literal(quoted: &Literal, f: &mut XmlFormatter<'_, '_>) {
    let source = f.context().source();
    let quote = match quoted.quote {
        Quote::Single => token("'"),
        Quote::Double => token("\""),
    };
    write!(f, [quote, text(quoted.span.slice(source)).without_expand_parent(), quote]);
}

/// `<?xml` and the character after it. Prettier trims the trailing whitespace of a line it breaks;
/// the printer here never writes it, so the whitespace prints only where the line does not break.
fn write_declaration_open<'a>(open: &'a str, f: &mut XmlFormatter<'_, 'a>) {
    write!(f, text(&open[..5]));
    match &open[5..] {
        " " => write!(f, if_group_fits_on_line(&token(" "))),
        "\t" => write!(f, if_group_fits_on_line(&text("\t"))),
        other => write!(f, text(other).without_expand_parent()),
    }
}

fn write_external_id(external_id: &ExternalId, f: &mut XmlFormatter<'_, '_>) {
    match external_id.kind {
        ExternalIdKind::System => write!(
            f,
            group(&format_with(|f| {
                write!(f, token("SYSTEM"));
                write!(
                    f,
                    indent(&format_with(|f| {
                        write!(f, soft_line_break_or_space());
                        literal(&external_id.system_id, f);
                    }))
                );
            }))
        ),
        ExternalIdKind::Public => write!(
            f,
            [
                group(&format_with(|f| {
                    write!(f, token("PUBLIC"));
                    write!(
                        f,
                        indent(&format_with(|f| {
                            write!(f, soft_line_break_or_space());
                            literal(external_id.public_id.as_ref().unwrap(), f);
                        }))
                    );
                })),
                indent(&format_with(|f| {
                    write!(f, soft_line_break_or_space());
                    literal(&external_id.system_id, f);
                })),
            ]
        ),
    }
}

/// `<!DOCTYPE name`, the external id, and (which `@prettier/plugin-xml` cannot read) the internal subset as written.
fn write_doctype(doctype: &DocType, f: &mut XmlFormatter<'_, '_>) {
    let source = f.context().source();
    write!(
        f,
        group(&format_with(|f| {
            write!(f, [token("<!DOCTYPE"), token(" "), text(doctype.name.slice(source))]);
            if let Some(external_id) = &doctype.external_id {
                write!(f, token(" "));
                write_external_id(external_id, f);
            }
            if let Some(subset) = doctype.internal_subset {
                write!(
                    f,
                    [
                        token(" "),
                        token("["),
                        text(subset.slice(source)).without_expand_parent(),
                        token("]"),
                    ]
                );
            }
            write!(f, token(">"));
        }))
    );
}
