//! Iterator implementations for `ArenaVec<T>` in AstNode.
//!
//! `impl_ast_node_vec!` generates the iterator for each element type.
//! The span getter returns `None` for elements the formatter never prints (dropped empty statements),
//! which are skipped when computing `following_span_start`.

use oxc_allocator::{ArenaRow, ArenaVec, RowContext};
use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::utils::{is_dropped_statement, statement_span};

use super::{AstNode, AstNodes};

/// Iterator for `AstNode<ArenaVec<T>>`.
pub struct AstNodeIterator<'parent, 'a, T> {
    rows: RowContext<'a>,
    inner: std::slice::Iter<'a, T>,
    parent: AstNodes<'parent, 'a>,
    /// The `following_span_start` for the last element when there's no next element in this iterator.
    ///
    /// This is essential for [`Comments::get_trailing_comments`] to correctly distinguish trailing
    /// comments from leading comments of the following sibling. When `following_span_start` is 0,
    /// comments after the last element are treated as its trailing comments. But when set to
    /// the next sibling's span start, `get_trailing_comments` can properly determine which
    /// comments belong to the current node vs the following sibling outside this iterator.
    ///
    /// Example: For directives, without this field, comments between the last directive and
    /// first statement would be incorrectly treated as trailing comments of the directive,
    /// when they should be leading comments of the statement.
    ///
    /// See [`Comments::get_trailing_comments`] in `crates/oxc_formatter/src/formatter/comments.rs`
    /// for the detailed handling logic.
    ///
    /// [`Comments::get_trailing_comments`]: crate::formatter::Comments::get_trailing_comments
    following_span_start: u32,
    /// Computes `following_span_start` from a following element.
    /// `None` marks elements the formatter never prints;
    /// they are skipped so comments around them attach to the surviving neighbors.
    get_following_span_start: fn(&T, RowContext<'a>) -> Option<u32>,
}

/// Custom span getter for Statement that handles decorated exports.
/// <https://github.com/oxc-project/oxc/issues/10409>
///
/// Returns `None` for statements dropped from statement lists.
fn get_statement_span(stmt: &Statement<'_>, rows: RowContext<'_>) -> Option<u32> {
    if is_dropped_statement(stmt) {
        return None;
    }
    Some(statement_span(stmt, rows).start)
}

macro_rules! impl_ast_node_vec {
    ($type:ty) => {
        impl_ast_node_vec!($type, false, |n: &$type, rows| Some(n.span_in(rows).start));
    };
    ($type:ty, has_following_span_in_the_last_item) => {
        impl_ast_node_vec!($type, true, |n: &$type, rows| Some(n.span_in(rows).start));
    };
    ($type:ty, $has_following_span_in_the_last_item:tt, $get_span:expr) => {
        impl_ast_node_vec!($type, $type, $has_following_span_in_the_last_item, $get_span);
    };
    (row $type:ty) => {
        impl_ast_node_vec!($type, ArenaRow<'a, $type>, false, |n, rows| Some(n.span_in(rows).start), row);
    };
    (@borrow $rows:expr, $n:expr, row) => { $rows.read($n) };
    (@borrow $rows:expr, $n:expr) => { $n };
    ($type:ty, $stored:ty, $has_following_span_in_the_last_item:tt, $get_span:expr $(, $row:ident)?) => {
        impl<'parent, 'a> AstNode<'parent, 'a, ArenaVec<'a, $stored>> {
            pub fn iter(&self) -> AstNodeIterator<'parent, 'a, $stored> {
                AstNodeIterator {
                    rows: self.rows,
                    inner: self.inner.iter(),
                    parent: self.parent,
                    following_span_start: if $has_following_span_in_the_last_item {
                        self.following_span_start
                    } else {
                        0
                    },
                    get_following_span_start: $get_span,
                }
            }

            pub fn first(&self) -> Option<AstNode<'parent, 'a, $type>> {
                self.iter().next()
            }

            pub fn last(&self) -> Option<AstNode<'parent, 'a, $type>> {
                let following = if $has_following_span_in_the_last_item {
                    self.following_span_start
                } else {
                    0
                };
                self.inner.last().map(|item| AstNode::<$type> {
                    rows: self.rows,
                    inner: impl_ast_node_vec!(@borrow self.rows, item $(, $row)?),
                    parent: self.parent,
                    following_span_start: following,
                })
            }
        }

        impl<'parent, 'a> Iterator for AstNodeIterator<'parent, 'a, $stored> {
            type Item = AstNode<'parent, 'a, $type>;
            fn next(&mut self) -> Option<Self::Item> {
                let item = self.inner.next()?;
                let following_span_start = self
                    .inner
                    .clone()
                    .find_map(|n| (self.get_following_span_start)(n, self.rows))
                    .unwrap_or(self.following_span_start);
                Some(AstNode { rows: self.rows, inner: impl_ast_node_vec!(@borrow self.rows, item $(, $row)?), parent: self.parent, following_span_start })
            }
        }

        impl<'parent, 'a> IntoIterator for &AstNode<'parent, 'a, ArenaVec<'a, $stored>> {
            type Item = AstNode<'parent, 'a, $type>;
            type IntoIter = AstNodeIterator<'parent, 'a, $stored>;
            fn into_iter(self) -> Self::IntoIter {
                self.iter()
            }
        }
    };
}

impl_ast_node_vec!(Expression<'a>);
impl_ast_node_vec!(ArrayExpressionElement<'a>);
impl_ast_node_vec!(ObjectPropertyKind<'a>);
impl_ast_node_vec!(row TemplateElement<'a>);
impl_ast_node_vec!(Argument<'a>);
impl_ast_node_vec!(VariableDeclarator<'a>);
impl_ast_node_vec!(row SwitchCase<'a>);
impl_ast_node_vec!(ClassElement<'a>);
impl_ast_node_vec!(ImportDeclarationSpecifier<'a>);
impl_ast_node_vec!(row ImportAttribute<'a>);
impl_ast_node_vec!(ExportSpecifier<'a>);
impl_ast_node_vec!(JSXAttributeItem<'a>);
impl_ast_node_vec!(JSXChild<'a>);
impl_ast_node_vec!(row TSEnumMember<'a>);
impl_ast_node_vec!(TSType<'a>);
impl_ast_node_vec!(TSTupleElement<'a>);
impl_ast_node_vec!(row TSTypeParameter<'a>);
impl_ast_node_vec!(row TSClassImplements<'a>);
impl_ast_node_vec!(TSSignature<'a>);
impl_ast_node_vec!(TSIndexSignatureName<'a>);
impl_ast_node_vec!(row TSInterfaceHeritage<'a>);
impl_ast_node_vec!(Decorator<'a>);
// Directive needs `following_span_start` to distinguish trailing comments from leading comments
// of the first statement. See the struct field comment for `following_span_start` for details.
impl_ast_node_vec!(Directive<'a>, has_following_span_in_the_last_item);
// These types need `following_span_start` to correctly attribute comments between
// the last item and the rest element (e.g., `[a, /** @type {string[]} */ ...rest]`).
impl_ast_node_vec!(FormalParameter<'a>, has_following_span_in_the_last_item);
impl_ast_node_vec!(BindingProperty<'a>, has_following_span_in_the_last_item);
impl_ast_node_vec!(AssignmentTargetProperty<'a>, has_following_span_in_the_last_item);
impl_ast_node_vec!(ArrayPatternElement<'a>, has_following_span_in_the_last_item);
impl_ast_node_vec!(ArrayAssignmentTargetElement<'a>, has_following_span_in_the_last_item);

// Custom get_span for Statement to handle decorated exports.
// <https://github.com/oxc-project/oxc/issues/10409>
impl_ast_node_vec!(Statement<'a>, false, get_statement_span);
