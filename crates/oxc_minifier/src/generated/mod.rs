#[expect(dead_code)]
pub mod ancestor;
pub mod traverse;
pub mod walk;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

use crate::{Traverse, TraverseCtx};

/// Re-walk one statement list with the ancestor stack and scopes the current
/// traversal already established for that list.
///
/// # Safety
///
/// Call this only from `exit_statements` for `stmts`, while the generated walk
/// still has that list's parent on the ancestor stack. `walk_statements` then
/// pushes and pops the same ancestors a normal traversal of the list would.
pub unsafe fn rewalk_statements<'a, Tr: Traverse<'a>>(
    traverser: &mut Tr,
    stmts: &mut ArenaVec<'a, Statement<'a>>,
    ctx: &mut TraverseCtx<'a>,
) {
    // SAFETY: forwarded from the caller. The pointer stays valid for the walk,
    // and `walk_statements` does not retain it.
    unsafe { walk::walk_statements(traverser, std::ptr::from_mut(stmts), ctx) };
}
