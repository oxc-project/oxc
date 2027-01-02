//! MDX v3: JSX elements, `{…}` and ESM. What is between two tags is Markdown, printed as anywhere else.
//!
//! - JavaScript is formatted by the session's dispatcher, or as written
//! - JSX is no container to the parser: the root stays the enclosing container's column, however deep the elements.
//!   Lines that must return there (a template literal's) do so by the root `source.rs` opens, or a literal line break (`raw.rs`)
//!
//! What only MDX has is here, the Markdown printer calls it by name (`mdx::`):
//!
//! - `block.rs`: elements and expressions between blocks, the gaps around them, ignored blocks
//! - `inline.rs`: the same in text
//! - `tag.rs`: a tag's layout
//! - `js.rs`: JavaScript, through the dispatcher
//! - `raw.rs`: tags and expressions over several lines, as written
//! - `source.rs`: columns in the source, which the lines of `raw.rs` are measured by
//!
//! Where only the grammar differs, the Markdown printer asks `MarkdownFormatContext::constructs`.

mod block;
mod inline;
mod js;
mod raw;
mod source;
mod tag;

pub use block::{
    comment, double_gap, is_ignored, write_directive_body, write_element, write_expression,
    write_ignored, write_ignored_gap, write_space_before_esm,
};
pub use inline::{
    closing_tag_word, collect_element, collect_expression, first_word, follows_tag, has_multi_line,
    is_between_elements, is_leaf_directive, joined_tag, push_space_after,
};
pub use js::{JsInMdx, write_esm};
pub use raw::keep_line;
pub use source::{
    State, container_lines, in_footnote, in_list_item, in_quote, list_column, start_phrasing,
};
