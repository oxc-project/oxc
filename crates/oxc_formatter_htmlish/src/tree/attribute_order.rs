//! The order `sortAttributes` prints an Angular element's attributes in,
//! as [prettier-plugin-organize-attributes] organizes them.
//!
//! [prettier-plugin-organize-attributes]: https://github.com/NiklasPor/prettier-plugin-organize-attributes

use std::{cmp::Ordering, sync::Arc};

use lazy_regex::{Regex, RegexBuilder};
use oxc_htmlish_parser::ast::{Attribute, AttributeKind, NodeId, NodeKind};

use super::Tree;
use crate::format::HtmlishEmbeddedIn;

/// Places the attributes no group matches.
const DEFAULT_GROUP: &str = "$DEFAULT";

/// The plugin's presets: a name for one pattern, or for a list of other presets.
enum Preset {
    Pattern(&'static str),
    Group(&'static [&'static str]),
}

fn preset(name: &str) -> Option<Preset> {
    Some(match name {
        "$CLASS" => Preset::Pattern("^class$"),
        "$ID" => Preset::Pattern("^id$"),
        "$NAME" => Preset::Pattern("^name$"),
        "$DATA" => Preset::Pattern("^data-"),
        "$SRC" => Preset::Pattern("^src$"),
        "$FOR" => Preset::Pattern("^for$"),
        "$TYPE" => Preset::Pattern("^type$"),
        "$HREF" => Preset::Pattern("^href$"),
        "$VALUE" => Preset::Pattern("^value$"),
        "$TITLE" => Preset::Pattern("^title$"),
        "$ALT" => Preset::Pattern("^alt$"),
        "$ROLE" => Preset::Pattern("^role$"),
        "$ARIA" => Preset::Pattern("^aria-"),
        "$ANGULAR_STRUCTURAL_DIRECTIVE" => Preset::Pattern(r"^\*"),
        "$ANGULAR_TWO_WAY_BINDING" => Preset::Pattern(r"^\[\("),
        "$ANGULAR_ANIMATION" => Preset::Pattern("^@"),
        "$ANGULAR_ANIMATION_INPUT" => Preset::Pattern(r"^\[@"),
        "$ANGULAR_INPUT" => Preset::Pattern(r"^\[[^(@]"),
        "$ANGULAR_OUTPUT" => Preset::Pattern(r"^\("),
        "$ANGULAR_ELEMENT_REF" => Preset::Pattern("^#"),
        "$VUE_ATTRIBUTE" => Preset::Pattern("^v-"),
        "$ANGULAR" => Preset::Group(&[
            "$CLASS",
            "$ID",
            "$ANGULAR_ELEMENT_REF",
            "$ANGULAR_STRUCTURAL_DIRECTIVE",
            "$ANGULAR_ANIMATION",
            "$ANGULAR_ANIMATION_INPUT",
            "$ANGULAR_TWO_WAY_BINDING",
            "$ANGULAR_INPUT",
            "$ANGULAR_OUTPUT",
        ]),
        "$CODE_GUIDE" => Preset::Group(&[
            "$CLASS", "$ID", "$NAME", "$DATA", "$SRC", "$FOR", "$TYPE", "$HREF", "$VALUE",
            "$TITLE", "$ALT", "$ROLE", "$ARIA",
        ]),
        "$HTML" => Preset::Group(&["$CLASS", "$ID"]),
        "$VUE" => Preset::Group(&["$CLASS", "$ID", "$VUE_ATTRIBUTE"]),
        _ => return None,
    })
}

/// How the attributes of one group are ordered.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum AttributeSortOrder {
    /// As written.
    #[default]
    None,
    /// By name, ascending.
    Asc,
    /// By name, descending.
    Desc,
}

#[derive(Debug)]
enum Group {
    Pattern(Regex),
    Default,
}

/// The resolved groups and order, compiled once and shared by every file.
#[derive(Debug, Clone)]
pub struct SortAttributesOptions {
    groups: Arc<[Group]>,
    /// The groups as configured, which tell two options apart.
    queries: Arc<[String]>,
    order: AttributeSortOrder,
    ignore_case: bool,
}

impl PartialEq for SortAttributesOptions {
    fn eq(&self, other: &Self) -> bool {
        self.queries == other.queries
            && self.order == other.order
            && self.ignore_case == other.ignore_case
    }
}

impl Eq for SortAttributesOptions {}

impl SortAttributesOptions {
    /// Compile `groups` (regular expressions, presets or [`DEFAULT_GROUP`]), matched top to bottom.
    /// No groups is the `$ANGULAR` preset, and without [`DEFAULT_GROUP`] the attributes no group matches come last.
    ///
    /// # Errors
    /// Returns an error naming the first group that is no valid regular expression.
    pub fn new(
        groups: &[String],
        order: AttributeSortOrder,
        ignore_case: bool,
    ) -> Result<Self, String> {
        let queries: Arc<[String]> = if groups.is_empty() {
            Arc::from([String::from("$ANGULAR")])
        } else {
            Arc::from(groups)
        };
        let mut compiled = Vec::new();
        for query in queries.iter() {
            push_groups(query, ignore_case, &mut compiled)?;
        }
        if !compiled.iter().any(|group| matches!(group, Group::Default)) {
            compiled.push(Group::Default);
        }
        Ok(Self { groups: compiled.into(), queries, order, ignore_case })
    }

    /// The index of the first group `name` falls in.
    fn group_of(&self, name: &str) -> usize {
        self.groups
            .iter()
            .position(|group| matches!(group, Group::Pattern(regex) if regex.is_match(name)))
            .or_else(|| self.groups.iter().position(|group| matches!(group, Group::Default)))
            .unwrap_or(self.groups.len())
    }

    /// The indices of `names` by group, then within each group by [`AttributeSortOrder`];
    /// `None` when that is the order as written.
    /// The sort is stable: equal names, and a group left unordered, keep their order as written.
    fn order(&self, names: &[&str]) -> Option<Vec<usize>> {
        let groups: Vec<usize> = names.iter().map(|name| self.group_of(name)).collect();
        let mut order: Vec<usize> = (0..names.len()).collect();
        order.sort_by(|&a, &b| {
            groups[a].cmp(&groups[b]).then_with(|| match self.order {
                AttributeSortOrder::None => Ordering::Equal,
                AttributeSortOrder::Asc => compare_names(names[a], names[b]),
                AttributeSortOrder::Desc => compare_names(names[b], names[a]),
            })
        });
        order.iter().enumerate().any(|(index, &at)| index != at).then_some(order)
    }
}

impl Tree<'_> {
    /// Record the elements whose attributes `options` moves ([`Tree::attributes`]).
    /// An element keeps them as written where moving one could change what the tag means or where a comment sits:
    /// with a start-tag comment, a `prettier-ignore-attribute`, or the parent's placeholder (whose expressions evaluate in order).
    pub(super) fn order_attributes(
        &mut self,
        options: &SortAttributesOptions,
        embedded_in: Option<HtmlishEmbeddedIn>,
    ) {
        let (root, source) = (self.root, self.source);
        let movable = |attribute: &Attribute<'_>| {
            !matches!(attribute.kind, AttributeKind::AngularComment(_))
                && !embedded_in.is_some_and(|embedded| {
                    embedded.has_placeholder(attribute.name.slice(source))
                        || attribute
                            .value
                            .is_some_and(|value| embedded.has_placeholder(value.span.slice(source)))
                })
        };
        for (index, node) in root.nodes.iter().enumerate() {
            let NodeKind::Element(el) = &node.kind else { continue };
            let id = NodeId::from_index(index);
            if el.attributes.len() < 2
                || self.ignored_attributes(id).is_some()
                || !el.attributes.iter().all(movable)
            {
                continue;
            }
            let names: Vec<&str> =
                el.attributes.iter().map(|attribute| attribute.name.slice(source)).collect();
            if let Some(order) = options.order(&names) {
                self.attribute_orders.push((id, self.allocator.alloc_slice_copy(&order)));
            }
        }
    }
}

fn push_groups(query: &str, ignore_case: bool, groups: &mut Vec<Group>) -> Result<(), String> {
    if query == DEFAULT_GROUP {
        groups.push(Group::Default);
        return Ok(());
    }
    match preset(query) {
        Some(Preset::Pattern(pattern)) => {
            groups.push(Group::Pattern(compile(pattern, ignore_case)?));
        }
        Some(Preset::Group(presets)) => {
            for preset in presets {
                push_groups(preset, ignore_case, groups)?;
            }
        }
        None => groups.push(Group::Pattern(compile(query, ignore_case)?)),
    }
    Ok(())
}

fn compile(pattern: &str, ignore_case: bool) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .build()
        .map_err(|err| format!("Invalid `sortAttributes.groups` pattern `{pattern}`: {err}"))
}

/// Case-insensitive first, as the plugin's `localeCompare` reads letters, then as written for a stable tie-break.
fn compare_names(a: &str, b: &str) -> Ordering {
    let lower = |byte: &u8| byte.to_ascii_lowercase();
    a.as_bytes().iter().map(lower).cmp(b.as_bytes().iter().map(lower)).then_with(|| a.cmp(b))
}
