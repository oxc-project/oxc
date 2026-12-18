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
//! | [`try_print_require_call`]              | `require("...")`                                                       |
//! | [`try_print_define_property_call`]      | `Object.defineProperty(_, "name", ...)` / `Reflect....`                |
//! | [`try_print_exports_assignment_target`] | `exports[STR] = ...` / `exports.<non-ascii> = ...` / `module.exports…` |
//! | [`try_print_equality_string`]           | `key === "default"` / `key === "__esModule"` (and `==` / `!=` / `!==`) |
//!
//! Each helper returns `true` if it printed the construct, so the caller can
//! fall back to the default print path when the helper declines.
//!
//! [cjs-module-lexer]: https://github.com/nodejs/cjs-module-lexer

use oxc_ast::ast::{
    Argument, AssignmentExpression, AssignmentOperator, AssignmentTarget, CallExpression,
    Expression,
};
use oxc_str::JSStr;
use oxc_syntax::precedence::Precedence;

use crate::{
    Codegen, Context,
    binary_expr_visitor::BinaryishOperator,
    r#gen::{Gen, GenExpr},
};

/// Return `true` if `expr` prints as `exports` or `module.exports` (respecting symbol renames).
fn is_exports_or_module_exports(p: &Codegen<'_>, expr: &Expression<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(id) => p.get_identifier_reference_name(id) == "exports",
        Expression::StaticMemberExpression(member) => {
            !member.optional
                && member.property.name == "exports"
                && matches!(
                    member.object.without_parentheses(),
                    Expression::Identifier(id) if p.get_identifier_reference_name(id) == "module"
                )
        }
        _ => false,
    }
}

/// Print `require("...")` with a plain string literal so `cjs-module-lexer`
/// can detect re-export sources.
///
/// Skips the argument comments that `print_arguments` would preserve.
pub fn try_print_require_call(p: &mut Codegen<'_>, call: &CallExpression<'_>) -> bool {
    if !p.options.minify {
        return false;
    }
    let Some(str_lit) = call.common_js_require() else {
        return false;
    };
    p.print_ascii_byte(b'(');
    p.print_string_literal(str_lit, false);
    p.add_source_mapping_end(call.span);
    p.print_ascii_byte(b')');
    true
}

/// Print `Object.defineProperty(_, "name", ...)` / `Reflect.defineProperty(...)`
/// with the property-name argument as a plain string literal so
/// `cjs-module-lexer` can detect the export.
///
/// Skips the argument comments that `print_arguments` would preserve.
pub fn try_print_define_property_call(
    p: &mut Codegen<'_>,
    call: &CallExpression<'_>,
    ctx: Context,
) -> bool {
    if !p.options.minify {
        return false;
    }
    let Some(Argument::StringLiteral(name)) = call.arguments.get(1) else {
        return false;
    };
    if !call.callee.is_specific_member_access("Object", "defineProperty")
        && !call.callee.is_specific_member_access("Reflect", "defineProperty")
    {
        return false;
    }
    p.print_ascii_byte(b'(');
    for (i, arg) in call.arguments.iter().enumerate() {
        if i != 0 {
            p.print_comma();
            p.print_soft_space();
        }
        if i == 1 {
            p.print_string_literal(name, false);
        } else {
            arg.print(p, ctx);
        }
    }
    p.add_source_mapping_end(call.span);
    p.print_ascii_byte(b')');
    true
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
            let Expression::StringLiteral(key) = &member.expression else {
                return false;
            };
            if !member.object.is_specific_id("exports")
                && !member.object.is_specific_member_access("module", "exports")
            {
                return false;
            }
            member.object.print_expr(
                p,
                Precedence::Postfix,
                ctx.intersection(Context::FORBID_CALL),
            );
            if member.optional {
                p.print_str("?.");
            }
            p.print_ascii_byte(b'[');
            p.print_string_literal(key, false);
            p.print_ascii_byte(b']');
            true
        }
        AssignmentTarget::StaticMemberExpression(member)
            if p.options.ascii_only
                && assign.operator == AssignmentOperator::Assign
                && !member.optional
                && !member.property.name.is_ascii()
                && is_exports_or_module_exports(p, &member.object) =>
        {
            p.mark_comment_owner(member.node_id());
            p.mark_comment_owner(member.property.node_id());
            member.object.print_expr(
                p,
                Precedence::Postfix,
                ctx.intersection(Context::FORBID_CALL),
            );
            p.print_ascii_byte(b'[');
            p.add_source_mapping_for_name(member.property.span, &member.property.name);
            p.print_string_impl(JSStr::from(member.property.name.as_str()), false);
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
    p.print_string_literal(str_lit, false);
    true
}
