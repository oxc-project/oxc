//! Workarounds for [cjs-module-lexer].
//!
//! `cjs-module-lexer` is the heuristic parser Node uses (under
//! `--experimental-require-module` and on `require()` of an ESM graph) to
//! discover the named exports of a CommonJS module without executing it. It
//! does **not** run a real JS parser — it pattern-matches a fixed set of
//! syntactic shapes that bundlers (Babel, TypeScript, Rollup) emit when
//! lowering ESM to CJS. If codegen rewrites any of those shapes in a way
//! the heuristic doesn't recognise, Node silently drops the affected exports
//! and downstream `import { x } from "cjs-pkg"` fails at runtime.
//!
//! Two codegen options can break `cjs-module-lexer`:
//!
//! 1. **`minify`** (see <https://github.com/oxc-project/oxc/issues/22342>):
//!    `print_string_literal`'s `allow_backtick: true` tie-breaker in
//!    `calculate_quote_maybe_backtick` prefers backtick on equal cost, turning
//!    `"default"` into `` `default` ``. The lexer's pattern matcher accepts only
//!    plain string literals at the positions below, so we hand-print those
//!    positions with `allow_backtick: false`.
//! 2. **`ascii_only`** (see <https://github.com/oxc-project/oxc/issues/26514>):
//!    `cjs-module-lexer` does not accept `\u` escapes in identifiers, so
//!    escaping `exports.café = …` to `exports.caf\u00E9 = …` hides the named
//!    export from Node. For direct property assignments on `exports` /
//!    `module.exports`, we print a plain-string computed key
//!    (`exports["caf\u00E9"] = …`, `allow_backtick: false`) instead.
//!
//! The positions we preserve:
//!
//! | Helper                                  | Pattern                                                                |
//! | --------------------------------------- | ---------------------------------------------------------------------- |
//! | [`quoted_argument`]                     | `require("...")`, `Object.defineProperty(_, "name", ...)` / `Reflect…`  |
//! | [`try_print_exports_assignment_target`] | `exports[STR] = ...` / `exports.<non-ascii> = ...` / `module.exports…` |
//! | [`try_print_equality_string`]           | `key === "default"` / `key === "__esModule"` (and `==` / `!=` / `!==`) |
//!
//! [cjs-module-lexer]: https://github.com/nodejs/cjs-module-lexer

use oxc_ast::ast::{
    Argument, AssignmentExpression, AssignmentOperator, AssignmentTarget, CallExpression,
    Expression,
};
use oxc_str::JSStr;

use crate::{Codegen, Context, binary_expr_visitor::BinaryishOperator};

/// Return `true` if `expr` prints as `exports` or `module.exports` (respecting symbol renames).
fn is_exports_or_module_exports(p: &Codegen<'_>, expr: &Expression<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(id) => p.get_identifier_reference_name(p.rows.read(id)) == "exports",
        Expression::StaticMemberExpression(member) => {
            !p.rows.read(member).optional
                && p.rows.read(member).property.name == "exports"
                && matches!(
                    member.object.without_parentheses(),
                    Expression::Identifier(id) if p.get_identifier_reference_name(p.rows.read(id)) == "module"
                )
        }
        _ => false,
    }
}

/// Argument that must stay a plain string literal for `cjs-module-lexer`.
pub fn quoted_argument(call: &CallExpression<'_>) -> Option<usize> {
    if call.common_js_require().is_some() {
        Some(0)
    } else if matches!(call.arguments.get(1), Some(Argument::StringLiteral(_)))
        && (call.callee.is_specific_member_access("Object", "defineProperty")
            || call.callee.is_specific_member_access("Reflect", "defineProperty"))
    {
        Some(1)
    } else {
        None
    }
}

/// Print `exports[STR] = …` / `module.exports[STR] = …` (under `minify`) and
/// `exports.<non-ascii> = …` / `module.exports.<non-ascii> = …` (under
/// `ascii_only`) with a plain string literal computed key so
/// `cjs-module-lexer` can detect the export.
pub fn try_print_exports_assignment_target(
    p: &mut Codegen<'_>,
    assign: &AssignmentExpression<'_>,
    ctx: Context,
) -> bool {
    if !p.options.minify && !p.options.ascii_only {
        return false;
    }
    match &assign.left {
        AssignmentTarget::ComputedMemberExpression(member) if p.options.minify => {
            let Expression::StringLiteral(key) = &p.rows.read(member).expression else {
                return false;
            };
            if !p.rows.read(member).object.is_specific_id("exports")
                && !p.rows.read(member).object.is_specific_member_access("module", "exports")
            {
                return false;
            }
            p.print_member_object(&p.rows.read(member).object, ctx);
            if p.rows.read(member).optional {
                p.print_str("?.");
            }
            p.print_ascii_byte(b'[');
            p.print_module_string(p.rows.read(key));
            p.print_ascii_byte(b']');
            true
        }
        AssignmentTarget::StaticMemberExpression(member)
            if p.options.ascii_only
                && assign.operator == AssignmentOperator::Assign
                && !p.rows.read(member).optional
                && !p.rows.read(member).property.name.is_ascii()
                && is_exports_or_module_exports(p, &p.rows.read(member).object) =>
        {
            p.print_member_object(&p.rows.read(member).object, ctx);
            p.print_ascii_byte(b'[');
            p.print_inline_leading_comments(p.rows.read(member).property.node_id());
            p.add_source_mapping_for_name(
                p.rows.read(member).property.span,
                &p.rows.read(member).property.name,
            );
            p.print_string_impl(JSStr::from(p.rows.read(member).property.name.as_str()), false);
            p.print_ascii_byte(b']');
            true
        }
        _ => false,
    }
}

/// Print `"default"` / `"__esModule"` as a plain string literal when they
/// appear as an operand of an equality comparison, so `cjs-module-lexer` can
/// recognise the re-export filter emitted by Babel / TypeScript / Rollup:
///
/// ```js
/// Object.keys(mod).forEach(function (key) {
///   if (key === "default" || key === "__esModule") return;
///   ...
/// });
/// ```
#[inline]
pub fn try_print_equality_string(
    p: &mut Codegen,
    operator: BinaryishOperator,
    operand: &Expression,
) -> bool {
    if !p.options.minify {
        return false;
    }
    let BinaryishOperator::Binary(op) = operator else {
        return false;
    };
    if !op.is_equality() {
        return false;
    }
    let Expression::StringLiteral(str_lit) = operand else {
        return false;
    };
    if !matches!(str_lit.value.as_str(), Some("default" | "__esModule")) {
        return false;
    }
    p.print_string_literal(p.rows.read(str_lit), false);
    true
}
