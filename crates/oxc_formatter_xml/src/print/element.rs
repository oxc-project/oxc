//! Elements: the start tag, then the content in one of the plugin's layouts.

use oxc_formatter_core::{
    builders::{
        group, hard_line_break, indent, soft_line_break, soft_line_break_or_space, space, text,
        token,
    },
    write,
};
use oxc_xml_parser::ast::{ContentKinds, Element, NodeId, NodeKind};

use super::{
    XmlFormatter,
    attribute::{sorted, write_attribute},
    content::{collect_fragments, has_ignore_ranges, write_verbatim},
    embed::write_embedded,
    format_with,
};
use crate::options::WhitespaceSensitivity;

pub fn write_element(id: NodeId, f: &mut XmlFormatter<'_, '_>) {
    let root = f.context().root();
    let source = f.context().source();
    let node = &root[id];
    let NodeKind::Element(element) = &node.kind else { unreachable!("not an element") };
    let options = *f.options();
    let name = element.name.span.slice(source);

    // `<`, the name and the attributes, one per line when they do not fit.
    let head = format_with(|f| {
        write!(f, [token("<"), text(name)]);
        if element.attributes.is_empty() {
            return;
        }
        let attributes: Vec<_> = if options.sort_attributes_by_key {
            sorted(&element.attributes, source)
        } else {
            element.attributes.iter().collect()
        };
        write!(
            f,
            indent(&format_with(|f| {
                write!(f, soft_line_break_or_space());
                for (index, attribute) in attributes.iter().enumerate() {
                    if index > 0 {
                        if options.single_attribute_per_line {
                            write!(f, hard_line_break());
                        } else {
                            write!(f, soft_line_break_or_space());
                        }
                    }
                    write_attribute(attribute, f);
                }
            }))
        );
    });
    // Between the attributes and `/>`.
    let before_close =
        format_with(|f| match (options.bracket_same_line, options.self_closing_space) {
            (true, true) => write!(f, space()),
            (true, false) => {}
            (false, true) => write!(f, soft_line_break_or_space()),
            (false, false) => write!(f, soft_line_break()),
        });

    if node.first_child.is_none() {
        write!(f, group(&format_with(|f| write!(f, [head, before_close, token("/>")]))));
        return;
    }

    let open_tag_content = format_with(|f| {
        write!(f, head);
        if !options.bracket_same_line {
            write!(f, soft_line_break());
        }
        write!(f, token(">"));
    });
    let open_tag = group(&open_tag_content);
    let end_name = element.end_tag.as_ref().map_or("", |end_tag| end_tag.name.slice(source));
    let close_tag_content = format_with(|f| write!(f, [token("</"), text(end_name), token(">")]));
    let close_tag = group(&close_tag_content);

    if write_embedded(id, name, element, &open_tag, &close_tag, f) {
        return;
    }

    if !is_whitespace_ignorable(root, source, id, element, name, options.whitespace_sensitivity) {
        write!(
            f,
            group(&format_with(|f| {
                write!(f, open_tag);
                write!(f, indent(&format_with(|f| write_verbatim(id, f))));
                write!(f, close_tag);
            }))
        );
        return;
    }

    let fragments = collect_fragments(id, options.whitespace_sensitivity, f);
    let layout_content = format_with(|f| {
        if fragments.is_preserved() {
            write!(f, open_tag);
            fragments.write_all(f);
            write!(f, close_tag);
        } else if fragments.is_empty() {
            write!(f, [head, before_close, token("/>")]);
        } else if fragments.is_single_text() {
            write!(f, open_tag);
            write!(
                f,
                indent(&format_with(|f| {
                    write!(f, soft_line_break());
                    fragments.write_first(f);
                }))
            );
            write!(f, [soft_line_break(), close_tag]);
        } else {
            write!(f, open_tag);
            fragments.write_lines(f);
            write!(f, [hard_line_break(), close_tag]);
        }
    });
    write!(f, group(&layout_content));
}

/// Whether the whitespace in the element's content may change: not under `strict`, not in `xsl:text`,
/// not under `xml:space="preserve"`, not beside CDATA, not around ignore ranges.
fn is_whitespace_ignorable(
    root: &oxc_xml_parser::ast::Root<'_>,
    source: &str,
    id: NodeId,
    element: &Element<'_>,
    name: &str,
    sensitivity: WhitespaceSensitivity,
) -> bool {
    sensitivity != WhitespaceSensitivity::Strict
        && name != "xsl:text"
        && !element.attributes.iter().any(|attribute| {
            attribute.name.span.slice(source) == "xml:space"
                && attribute.value.span.slice(source) == "preserve"
        })
        && !element.kinds.contains(ContentKinds::CDATA)
        && !has_ignore_ranges(root, source, id)
}
