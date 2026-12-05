//! [`crate::JsEmbeddedIn::pipes`]: a host's pipe (Angular's `a | name: x : y`), which the code holds as `(a) | new (~"name")((x), (y))`,
//! printed as the host writes it, laid out as Prettier lays out Angular's (`NGPipeExpression` in its binaryish printer):
//! the code holds no other `|` ([`super::template_expressions`] leaves one as written), nor any `new` but a pipe's.
//!
//! The rules live here, each asked from one line where the printer decides it for a binary
//! (find them by `host_pipe::`).

use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::{JsFormatter, prelude::*},
    parentheses::is_parenthesized_in_source,
    write,
};

/// `binary` is a pipe: `|`, `new (~"name")(…)` on its right.
#[inline]
pub fn is_pipe(binary: &BinaryExpression<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().reads_pipes()
        && binary.operator == BinaryOperator::BitwiseOR
        && matches!(&binary.right, Expression::NewExpression(new) if is_pipe_name(new))
}

/// `node` is a pipe ([`is_pipe`]).
pub fn is_pipe_node(node: &AstNodes<'_, '_>, f: &JsFormatter<'_, '_>) -> bool {
    matches!(node, AstNodes::BinaryExpression(binary) if is_pipe(binary, f))
}

/// `node` is a pipe's `new (~"name")(…)`, its arguments the pipe's.
pub fn is_pipe_arguments(node: &AstNodes<'_, '_>, f: &JsFormatter<'_, '_>) -> bool {
    matches!(node, AstNodes::NewExpression(new) if is_pipe_node(new.parent(), f))
}

/// The parent a pipe's argument has as the host reads it: the pipe, not its `new (~"name")(…)`.
/// A binary whose parent is one of its kind breaks its operator with the code before it
/// (`q + (foo(⏎…⏎) /⏎ 12)`, where `f(foo(⏎…⏎) / 12)` keeps it): a pipe in a pipe's argument too (`x | p: (foo(⏎…⏎)⏎ | q)`).
pub fn parent_as_read<'b, 'a>(
    parent: &'b AstNodes<'b, 'a>,
    f: &JsFormatter<'_, '_>,
) -> &'b AstNodes<'b, 'a> {
    if is_pipe_arguments(parent, f) { parent.parent() } else { parent }
}

/// `new`'s callee is a pipe's name, `~"name"`: a `~` the host's code never holds (Angular's lexer rejects one),
/// so no code but the host's pipe has it, and the name may be any word (`default`).
pub(super) fn is_pipe_name(new: &NewExpression<'_>) -> bool {
    new.type_arguments.is_none() && pipe_name(new).is_some()
}

fn pipe_name<'a>(new: &NewExpression<'a>) -> Option<&'a str> {
    match &new.callee {
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::BitwiseNot => {
            match &unary.argument {
                Expression::StringLiteral(name) => name.value.as_str(),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Writes a pipe's ` | name: x : y`, `|` on a line of its own when the chain breaks,
/// each `: argument` too, as Prettier prints them.
pub fn write_pipe<'a>(name: &AstNode<'_, 'a, Expression<'a>>, f: &mut JsFormatter<'_, 'a>) {
    let AstNodeKind::NewExpression(new) = name.as_kind() else {
        unreachable!("`is_pipe` checked its right side");
    };
    let name = pipe_name(new.as_ref()).expect("`is_pipe` checked its name");
    write!(f, [soft_line_break_or_space(), "| ", text(name)]);
    let arguments = new.arguments();
    if arguments.is_empty() {
        return;
    }
    let arguments = format_with(|f| {
        write!(f, [soft_line_break(), ": "]);
        for (i, argument) in arguments.iter().enumerate() {
            if i > 0 {
                write!(f, [soft_line_break_or_space(), ": "]);
            }
            write!(f, align(2, &group(&argument)));
        }
    });
    write!(f, group(&indent(&arguments)));
}

/// A pipe prints in parens but where Angular reads it whole without them, as Prettier prints it:
/// at the root, an array's element, a call's argument, an index,
/// an object's value (in the source's parens kept, as Prettier keeps them for AngularJS).
/// In parens: a pipe's argument, an operand, a member's object, a conditional's part, a template literal's substitution, a spread's argument,
/// an assignment's value, which Angular reads without them as the assignment piped (apps/oxfmt/DIVERGENCES.md#js-in-angular-assigned-pipe-in-parens).
pub fn needs_parens(
    binary: &AstNode<'_, '_, BinaryExpression<'_>>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    let span = binary.span();
    match binary.parent() {
        parent if f.context().is_embedded_root(parent) => false,
        AstNodes::ArrayExpression(_) => false,
        AstNodes::CallExpression(call) => call.callee.span() == span,
        AstNodes::ComputedMemberExpression(member) => member.object.span() == span,
        AstNodes::ObjectProperty(_) => is_parenthesized_in_source(span, binary.parent(), f),
        // A flattened chain's (`a | p | q`)
        AstNodes::BinaryExpression(parent) if is_pipe(parent, f) => parent.left.span() != span,
        _ => true,
    }
}

/// `span` is the left side of a pipe `parent`: it reads as the code before the pipe (Angular's pipe binds loosest),
/// which needs no parens of a binary's precedence (`a && b | p`).
pub fn is_left_of_pipe(span: Span, parent: &AstNodes<'_, '_>, f: &JsFormatter<'_, '_>) -> bool {
    matches!(parent, AstNodes::BinaryExpression(binary) if is_pipe(binary, f) && binary.left.span() == span)
}

/// The node a pipe chain whose left side `parent` is (a flattened `a | p | q` included) stands in:
/// a chain on a pipe's left lays out as the same code without the pipe
/// (apps/oxfmt/DIVERGENCES.md#js-in-angular-pipe-operand-as-root).
pub fn outside_pipe_chain<'b, 'a>(
    parent: &'b AstNodes<'b, 'a>,
    f: &JsFormatter<'_, '_>,
) -> &'b AstNodes<'b, 'a> {
    let mut node = parent;
    while is_pipe_node(node, f) {
        node = node.parent();
    }
    node
}
