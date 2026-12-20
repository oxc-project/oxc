// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Main entrypoint for the React Compiler.
//!
//! This module is a port of Program.ts from the TypeScript compiler. It orchestrates
//! the compilation of a program by:
//! 1. Finding program-level suppressions
//! 2. Discovering functions to compile (components, hooks)
//! 3. Processing each function through the compilation pipeline
//! 4. Applying compiled functions back to the AST

use cow_utils::CowUtils;
use memchr::memmem;
use oxc_ast::AstKind;
use oxc_ast::ast::*;
use oxc_ast::builder::AstBuilder;
use oxc_diagnostics::Diagnostics;
use oxc_span::{GetSpan, SPAN, SourceType, Span};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::diagnostics::{self, should_panic, with_fallback_label};
use crate::react_compiler_hir::ReactFunctionType;
use crate::react_compiler_hir::environment::{CompiledEnvironmentTemplate, CompilerWorkspace};
use crate::react_compiler_lowering::FunctionNode;
use crate::scope::ScopeResolver;
use oxc_allocator::{Allocator, ArenaBox, ArenaVec, CloneIn, GetAddress, GetAllocator};
use oxc_semantic::{AstNodes, NodeId, Scoping, Semantic, SemanticBuilder};
use oxc_syntax::identifier::is_identifier_name;
use oxc_syntax::keyword::is_reserved_keyword;
use oxc_syntax::scope::{ScopeFlags, ScopeId};

use super::compile_result::{
    CodegenFunction, CompileResult, FunctionCompilationOutcome, FunctionCompilationOutcomeKind,
    FunctionCompile, OutlinedFunction,
};
use super::imports::ProgramContext;
use super::pipeline;
use super::suppression::filter_suppressions_that_affect_function;
use super::suppression::find_program_suppressions;
use super::suppression::suppressions_to_diagnostics;
use crate::options::{
    CompilationMode, CompilerOutputMode, GatingConfig, PanicThreshold, PluginOptions,
};
use oxc_str::Ident;

// -----------------------------------------------------------------------
// Constants
// -----------------------------------------------------------------------

const DEFAULT_ESLINT_SUPPRESSIONS: &[&str] =
    &["react-hooks/exhaustive-deps", "react-hooks/rules-of-hooks"];

/// Directives that opt a function into memoization
const OPT_IN_DIRECTIVES: &[&str] = &["use forget", "use memo"];

/// Directives that opt a function out of memoization
const OPT_OUT_DIRECTIVES: &[&str] = &["use no forget", "use no memo"];

// -----------------------------------------------------------------------
// Internal types
// -----------------------------------------------------------------------

/// A function found in the program that should be compiled.
///
/// `'a` is the arena lifetime of the discovered oxc function node.
struct CompileSource<'b, 'a> {
    kind: CompileSourceKind,
    original_kind: OriginalFnKind,
    fn_start: Option<u32>,
    fn_end: Option<u32>,
    fn_scope_id: ScopeId,
    fn_type: ReactFunctionType,
    /// The discovered oxc function node, handed straight to lowering.
    fn_node: FunctionNode<'b, 'a>,
    /// Borrowed directives from the function body (for opt-in/opt-out checks).
    body_directives: &'b [Directive<'a>],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompileSourceKind {
    Original,
    Outlined,
}

// -----------------------------------------------------------------------
// Directive helpers
// -----------------------------------------------------------------------

/// Check if any opt-in directive is present in the given directives.
/// Returns the first matching directive value, or None.
///
/// Also checks for dynamic gating directives (`use memo if(...)`)
fn try_find_directive_enabling_memoization<'a>(
    directives: &[Directive<'a>],
    opts: &PluginOptions,
) -> Result<Option<&'a str>, Diagnostics> {
    if directives.is_empty() {
        return Ok(None);
    }

    // Check standard opt-in directives
    for directive in directives {
        if let Some(value) = directive.expression.value.as_str()
            && OPT_IN_DIRECTIVES.contains(&value)
        {
            return Ok(Some(value));
        }
    }

    // Check dynamic gating directives
    match find_directives_dynamic_gating(directives, opts) {
        Ok(Some(result)) => Ok(Some(result.directive)),
        Ok(None) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Check if any opt-out directive is present in the given directives.
pub(crate) fn find_directive_disabling_memoization<'a>(
    mut directives: impl Iterator<Item = &'a str>,
    custom_opt_out_directives: Option<&[String]>,
) -> Option<&'a str> {
    if let Some(custom_directives) = custom_opt_out_directives {
        directives.find(|d| custom_directives.iter().any(|c| c == d))
    } else {
        directives.find(|d| OPT_OUT_DIRECTIVES.contains(d))
    }
}

/// Result of a dynamic gating directive parse.
struct DynamicGatingResult<'a> {
    directive: &'a str,
    gating: GatingConfig,
}

/// Check for dynamic gating directives like `use memo if(identifier)`.
/// Returns the directive and gating config if found, or an error if malformed.
fn find_directives_dynamic_gating<'a>(
    directives: &[Directive<'a>],
    opts: &PluginOptions,
) -> Result<Option<DynamicGatingResult<'a>>, Diagnostics> {
    let Some(dynamic_gating) = &opts.dynamic_gating else {
        return Ok(None);
    };
    if directives.is_empty() {
        return Ok(None);
    }

    let mut errors = Diagnostics::new();
    let mut matches: Vec<(&'a str, String, Span)> = Vec::new();

    for directive in directives {
        let Some(value) = directive.expression.value.as_str() else {
            continue;
        };
        if let Some(ident) = parse_dynamic_gating_directive(value) {
            if is_valid_identifier(ident) {
                matches.push((value, ident.to_string(), directive.expression.span));
            } else {
                errors
                    .push(diagnostics::invalid_gating_directive(value, directive.expression.span));
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    if matches.len() > 1 {
        let names: Vec<&str> = matches.iter().map(|(directive, _, _)| *directive).collect();
        let spans = matches.iter().map(|(_, _, span)| *span);
        return Err(Diagnostics::from(diagnostics::multiple_gating_directives(&names, spans)));
    }

    if matches.len() == 1 {
        Ok(Some(DynamicGatingResult {
            directive: matches[0].0,
            gating: GatingConfig {
                source: dynamic_gating.source.clone(),
                import_specifier_name: matches[0].1.clone(),
            },
        }))
    } else {
        Ok(None)
    }
}

/// Parse a `use memo if(<condition>)` directive, returning the condition.
/// Exact equivalent of the TS DYNAMIC_GATING_DIRECTIVE regex
/// `^use memo if\(([^\)]*)\)$`: the condition may not contain `)` and the
/// directive must end at the closing paren.
fn parse_dynamic_gating_directive(value: &str) -> Option<&str> {
    let condition = value.strip_circumfix("use memo if(", ')')?;
    if condition.contains(')') {
        return None;
    }
    Some(condition)
}

/// Check if a string is a valid JavaScript identifier that is not a reserved
/// word (matching Babel's `isValidIdentifier`).
fn is_valid_identifier(s: &str) -> bool {
    is_identifier_name(s) && !is_reserved_keyword(s)
}

// -----------------------------------------------------------------------
// Name helpers
// -----------------------------------------------------------------------

/// Check if a string follows the React hook naming convention (use[A-Z0-9]...).
fn is_hook_name(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() >= 4
        && bytes[0] == b'u'
        && bytes[1] == b's'
        && bytes[2] == b'e'
        && bytes.get(3).is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// Check if a name looks like a React component (starts with uppercase letter).
fn is_component_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(|c| c.is_ascii_uppercase())
}

/// Check if an expression is a hook call (identifier with hook name, or
/// member expression `PascalCase.useHook`).
fn expr_is_hook(expr: &Expression) -> bool {
    match expr {
        Expression::Identifier(id) => is_hook_name(&id.name),
        Expression::StaticMemberExpression(member) => {
            // Property must be a hook name
            if !is_hook_name(&member.property.name) {
                return false;
            }
            // Object must be a PascalCase identifier
            if let Expression::Identifier(obj) = &member.object {
                obj.name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            } else {
                false
            }
        }
        _ => false,
    }
}

/// Whether an expression's sub-tree contains any optional chaining link. Mirrors
/// `convert_ast::ConvertCtx::expr_contains_optional`, used to decide whether a
/// `CallExpression` inside a `ChainExpression` was a regular call (before the
/// first `?.`, hook-checkable) or an optional call (not a hook).
fn expr_contains_optional(expr: &Expression) -> bool {
    match expr {
        Expression::CallExpression(c) => c.optional || expr_contains_optional(&c.callee),
        Expression::StaticMemberExpression(m) => m.optional || expr_contains_optional(&m.object),
        Expression::ComputedMemberExpression(m) => m.optional || expr_contains_optional(&m.object),
        Expression::PrivateFieldExpression(p) => p.optional || expr_contains_optional(&p.object),
        _ => false,
    }
}

/// Whether a `CallExpression` is a "regular" (non-optional) call. In Babel such a
/// call was a `CallExpression` (hook-checkable); optional / post-`?.` calls were
/// `OptionalCallExpression` (never treated as hooks). Matches the Babel-bridge
/// chain flattening exactly.
fn is_regular_call(call: &CallExpression) -> bool {
    !call.optional && !expr_contains_optional(&call.callee)
}

/// Get the inferred function name from a function's context.
///
/// For FunctionDeclaration: uses the `id` field.
/// For FunctionExpression/ArrowFunctionExpression: infers from parent context
/// (VariableDeclarator, etc.) which is passed explicitly since we don't have Babel paths.
fn get_function_name_from_id<'ast>(id: Option<&BindingIdentifier<'ast>>) -> Option<&'ast str> {
    id.map(|id| id.name.as_str())
}

// -----------------------------------------------------------------------
// AST traversal helpers
// -----------------------------------------------------------------------

/// Check if an expression is a "non-node" return value (indicating the function
/// is not a React component). This matches the TS `isNonNode` function.
fn is_non_node(expr: &Expression) -> bool {
    if let Expression::ParenthesizedExpression(parenthesized) = expr {
        return is_non_node(&parenthesized.expression);
    }
    matches!(
        expr,
        Expression::ObjectExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::BigIntLiteral(_)
            | Expression::ClassExpression(_)
            | Expression::NewExpression(_)
    )
}

/// Recursively check if a function body returns a non-React-node value.
/// Walks all return statements in the function (not in nested functions).
/// The last return statement visited (in DFS order) determines the result,
/// rather than short-circuiting on the first non-node return.
fn returns_non_node_in_stmts(stmts: &[Statement]) -> bool {
    let mut result = false;
    for stmt in stmts {
        returns_non_node_in_stmt(stmt, &mut result);
    }
    result
}

fn returns_non_node_in_stmt(stmt: &Statement, result: &mut bool) {
    match stmt {
        Statement::ReturnStatement(ret) => {
            *result = match &ret.argument {
                Some(arg) => is_non_node(arg),
                None => true, // bare `return;` with no argument is a non-node value
            };
        }
        Statement::BlockStatement(block) => {
            for s in &block.body {
                returns_non_node_in_stmt(s, result);
            }
        }
        Statement::IfStatement(if_stmt) => {
            returns_non_node_in_stmt(&if_stmt.consequent, result);
            if let Some(ref alt) = if_stmt.alternate {
                returns_non_node_in_stmt(alt, result);
            }
        }
        Statement::ForStatement(for_stmt) => returns_non_node_in_stmt(&for_stmt.body, result),
        Statement::WhileStatement(while_stmt) => returns_non_node_in_stmt(&while_stmt.body, result),
        Statement::DoWhileStatement(do_while) => returns_non_node_in_stmt(&do_while.body, result),
        Statement::ForInStatement(for_in) => returns_non_node_in_stmt(&for_in.body, result),
        Statement::ForOfStatement(for_of) => returns_non_node_in_stmt(&for_of.body, result),
        Statement::SwitchStatement(switch) => {
            for case in &switch.cases {
                for s in &case.consequent {
                    returns_non_node_in_stmt(s, result);
                }
            }
        }
        Statement::TryStatement(try_stmt) => {
            for s in &try_stmt.block.body {
                returns_non_node_in_stmt(s, result);
            }
            if let Some(ref handler) = try_stmt.handler {
                for s in &handler.body.body {
                    returns_non_node_in_stmt(s, result);
                }
            }
            if let Some(ref finalizer) = try_stmt.finalizer {
                for s in &finalizer.body {
                    returns_non_node_in_stmt(s, result);
                }
            }
        }
        Statement::LabeledStatement(labeled) => returns_non_node_in_stmt(&labeled.body, result),
        Statement::WithStatement(with) => returns_non_node_in_stmt(&with.body, result),
        // Skip nested function/class declarations -- they have their own returns.
        // All other statements (incl. TS-only declarations) are opaque here.
        _ => {}
    }
}

/// Check if a function returns non-node values.
/// For arrow functions with expression body, checks the expression directly.
/// For block bodies, walks the statements.
fn returns_non_node_fn(body: &FnBody) -> bool {
    match body {
        FnBody::Block(block) => returns_non_node_in_stmts(&block.statements),
        FnBody::Expression(expr) => is_non_node(expr),
    }
}

/// Check if a function body calls hooks or creates JSX.
/// Traverses the function body (not nested functions) looking for:
/// - CallExpression where callee is a hook
/// - JSXElement or JSXFragment
fn calls_hooks_or_creates_jsx_in_stmts(stmts: &[Statement]) -> bool {
    for stmt in stmts {
        if calls_hooks_or_creates_jsx_in_stmt(stmt) {
            return true;
        }
    }
    false
}

fn calls_hooks_or_creates_jsx_in_stmt(stmt: &Statement) -> bool {
    match stmt {
        Statement::ExpressionStatement(expr_stmt) => {
            calls_hooks_or_creates_jsx_in_expr(&expr_stmt.expression)
        }
        Statement::ReturnStatement(ret) => {
            if let Some(ref arg) = ret.argument {
                calls_hooks_or_creates_jsx_in_expr(arg)
            } else {
                false
            }
        }
        Statement::VariableDeclaration(var_decl) => {
            for decl in &var_decl.declarations {
                if let Some(ref init) = decl.init
                    && calls_hooks_or_creates_jsx_in_expr(init)
                {
                    return true;
                }
            }
            false
        }
        Statement::BlockStatement(block) => calls_hooks_or_creates_jsx_in_stmts(&block.body),
        Statement::IfStatement(if_stmt) => {
            calls_hooks_or_creates_jsx_in_expr(&if_stmt.test)
                || calls_hooks_or_creates_jsx_in_stmt(&if_stmt.consequent)
                || if_stmt
                    .alternate
                    .as_ref()
                    .is_some_and(|alt| calls_hooks_or_creates_jsx_in_stmt(alt))
        }
        Statement::ForStatement(for_stmt) => {
            if let Some(ref init) = for_stmt.init {
                match init {
                    ForStatementInit::VariableDeclaration(var_decl) => {
                        for decl in &var_decl.declarations {
                            if let Some(ref init) = decl.init
                                && calls_hooks_or_creates_jsx_in_expr(init)
                            {
                                return true;
                            }
                        }
                    }
                    // An expression `ForStatementInit` is an `Expression` (the
                    // enum inherits the Expression variants).
                    expr => {
                        if let Some(expr) = expr.as_expression()
                            && calls_hooks_or_creates_jsx_in_expr(expr)
                        {
                            return true;
                        }
                    }
                }
            }
            if let Some(ref test) = for_stmt.test
                && calls_hooks_or_creates_jsx_in_expr(test)
            {
                return true;
            }
            if let Some(ref update) = for_stmt.update
                && calls_hooks_or_creates_jsx_in_expr(update)
            {
                return true;
            }
            calls_hooks_or_creates_jsx_in_stmt(&for_stmt.body)
        }
        Statement::WhileStatement(while_stmt) => {
            calls_hooks_or_creates_jsx_in_expr(&while_stmt.test)
                || calls_hooks_or_creates_jsx_in_stmt(&while_stmt.body)
        }
        Statement::DoWhileStatement(do_while) => {
            calls_hooks_or_creates_jsx_in_stmt(&do_while.body)
                || calls_hooks_or_creates_jsx_in_expr(&do_while.test)
        }
        Statement::ForInStatement(for_in) => {
            calls_hooks_or_creates_jsx_in_expr(&for_in.right)
                || calls_hooks_or_creates_jsx_in_stmt(&for_in.body)
        }
        Statement::ForOfStatement(for_of) => {
            calls_hooks_or_creates_jsx_in_expr(&for_of.right)
                || calls_hooks_or_creates_jsx_in_stmt(&for_of.body)
        }
        Statement::SwitchStatement(switch) => {
            if calls_hooks_or_creates_jsx_in_expr(&switch.discriminant) {
                return true;
            }
            for case in &switch.cases {
                if let Some(ref test) = case.test
                    && calls_hooks_or_creates_jsx_in_expr(test)
                {
                    return true;
                }
                if calls_hooks_or_creates_jsx_in_stmts(&case.consequent) {
                    return true;
                }
            }
            false
        }
        Statement::ThrowStatement(throw) => calls_hooks_or_creates_jsx_in_expr(&throw.argument),
        Statement::TryStatement(try_stmt) => {
            if calls_hooks_or_creates_jsx_in_stmts(&try_stmt.block.body) {
                return true;
            }
            if let Some(ref handler) = try_stmt.handler
                && calls_hooks_or_creates_jsx_in_stmts(&handler.body.body)
            {
                return true;
            }
            if let Some(ref finalizer) = try_stmt.finalizer
                && calls_hooks_or_creates_jsx_in_stmts(&finalizer.body)
            {
                return true;
            }
            false
        }
        Statement::LabeledStatement(labeled) => calls_hooks_or_creates_jsx_in_stmt(&labeled.body),
        Statement::WithStatement(with) => {
            calls_hooks_or_creates_jsx_in_expr(&with.object)
                || calls_hooks_or_creates_jsx_in_stmt(&with.body)
        }
        // Nested function declarations have their own returns; class bodies in the
        // Babel bridge carried no extracted hook/JSX metadata (always `false`), so
        // class declarations never contributed here. All other statements (incl.
        // TS-only declarations) are opaque.
        _ => false,
    }
}

fn calls_hooks_or_creates_jsx_in_expr(expr: &Expression) -> bool {
    /// Whether an argument expression is a nested function (skipped by the walk).
    fn is_nested_fn(arg: &Expression) -> bool {
        matches!(arg, Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_))
    }

    match expr {
        // JSX creates
        Expression::JSXElement(_) | Expression::JSXFragment(_) => true,

        // Hook calls. Only a "regular" (non-optional) call's callee is hook-checked;
        // optional calls (Babel `OptionalCallExpression`) never count as hooks, but
        // their callee/args are still searched.
        Expression::CallExpression(call) => {
            if is_regular_call(call) && expr_is_hook(&call.callee) {
                return true;
            }
            // Also check arguments for JSX/hooks (but not nested functions)
            if calls_hooks_or_creates_jsx_in_expr(&call.callee) {
                return true;
            }
            for arg in &call.arguments {
                // Skip function arguments -- they are nested functions
                if let Some(arg) = arg.as_expression() {
                    if is_nested_fn(arg) {
                        continue;
                    }
                    if calls_hooks_or_creates_jsx_in_expr(arg) {
                        return true;
                    }
                } else if let Argument::SpreadElement(s) = arg
                    && calls_hooks_or_creates_jsx_in_expr(&s.argument)
                {
                    return true;
                }
            }
            false
        }
        // Optional chaining (`a?.b`, `a?.()`): Babel modeled these as
        // Optional{Member,Call}Expression. Recurse into the inner element, where
        // per-call hook checks honor the optional flag via `is_regular_call`.
        Expression::ChainExpression(chain) => {
            calls_hooks_or_creates_jsx_in_chain_element(&chain.expression)
        }

        // Binary/logical
        Expression::BinaryExpression(bin) => {
            calls_hooks_or_creates_jsx_in_expr(&bin.left)
                || calls_hooks_or_creates_jsx_in_expr(&bin.right)
        }
        Expression::LogicalExpression(log) => {
            calls_hooks_or_creates_jsx_in_expr(&log.left)
                || calls_hooks_or_creates_jsx_in_expr(&log.right)
        }
        Expression::ConditionalExpression(cond) => {
            calls_hooks_or_creates_jsx_in_expr(&cond.test)
                || calls_hooks_or_creates_jsx_in_expr(&cond.consequent)
                || calls_hooks_or_creates_jsx_in_expr(&cond.alternate)
        }
        Expression::AssignmentExpression(assign) => {
            calls_hooks_or_creates_jsx_in_expr(&assign.right)
        }
        Expression::SequenceExpression(seq) => {
            seq.expressions.iter().any(calls_hooks_or_creates_jsx_in_expr)
        }
        Expression::UnaryExpression(unary) => calls_hooks_or_creates_jsx_in_expr(&unary.argument),
        Expression::UpdateExpression(update) => match &update.argument {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(_) => false,
            target => {
                target.as_member_expression().is_some_and(calls_hooks_or_creates_jsx_in_member)
            }
        },
        Expression::StaticMemberExpression(member) => {
            calls_hooks_or_creates_jsx_in_expr(&member.object)
        }
        Expression::ComputedMemberExpression(member) => {
            calls_hooks_or_creates_jsx_in_expr(&member.object)
                || calls_hooks_or_creates_jsx_in_expr(&member.expression)
        }
        Expression::PrivateFieldExpression(member) => {
            calls_hooks_or_creates_jsx_in_expr(&member.object)
        }
        Expression::AwaitExpression(await_expr) => {
            calls_hooks_or_creates_jsx_in_expr(&await_expr.argument)
        }
        Expression::YieldExpression(yield_expr) => {
            yield_expr.argument.as_ref().is_some_and(|arg| calls_hooks_or_creates_jsx_in_expr(arg))
        }
        Expression::TaggedTemplateExpression(tagged) => {
            calls_hooks_or_creates_jsx_in_expr(&tagged.tag)
                || tagged.quasi.expressions.iter().any(calls_hooks_or_creates_jsx_in_expr)
        }
        Expression::TemplateLiteral(tl) => {
            tl.expressions.iter().any(calls_hooks_or_creates_jsx_in_expr)
        }
        Expression::ArrayExpression(arr) => arr.elements.iter().any(|e| match e {
            ArrayExpressionElement::SpreadElement(s) => {
                calls_hooks_or_creates_jsx_in_expr(&s.argument)
            }
            ArrayExpressionElement::Elision(_) => false,
            other => other.as_expression().is_some_and(calls_hooks_or_creates_jsx_in_expr),
        }),
        Expression::ObjectExpression(obj) => obj.properties.iter().any(|prop| match prop {
            ObjectPropertyKind::SpreadProperty(s) => {
                calls_hooks_or_creates_jsx_in_expr(&s.argument)
            }
            // Object methods (`{ foo() {} }`, getters/setters): Babel modeled these
            // as `ObjectMethod` and traversed their body statements. Regular
            // properties traverse their value (nested functions are skipped).
            ObjectPropertyKind::MethodProperty(p) => p
                .value
                .body
                .as_ref()
                .is_some_and(|body| calls_hooks_or_creates_jsx_in_stmts(&body.statements)),
            ObjectPropertyKind::ObjectProperty(p) => calls_hooks_or_creates_jsx_in_expr(&p.value),
        }),
        Expression::ParenthesizedExpression(paren) => {
            calls_hooks_or_creates_jsx_in_expr(&paren.expression)
        }
        Expression::TSAsExpression(ts) => calls_hooks_or_creates_jsx_in_expr(&ts.expression),
        Expression::TSSatisfiesExpression(ts) => calls_hooks_or_creates_jsx_in_expr(&ts.expression),
        Expression::TSNonNullExpression(ts) => calls_hooks_or_creates_jsx_in_expr(&ts.expression),
        Expression::TSTypeAssertion(ts) => calls_hooks_or_creates_jsx_in_expr(&ts.expression),
        Expression::TSInstantiationExpression(ts) => {
            calls_hooks_or_creates_jsx_in_expr(&ts.expression)
        }
        Expression::NewExpression(new) => {
            if calls_hooks_or_creates_jsx_in_expr(&new.callee) {
                return true;
            }
            new.arguments.iter().any(|a| {
                if let Some(a) = a.as_expression() {
                    if is_nested_fn(a) {
                        return false;
                    }
                    calls_hooks_or_creates_jsx_in_expr(a)
                } else if let Argument::SpreadElement(s) = a {
                    calls_hooks_or_creates_jsx_in_expr(&s.argument)
                } else {
                    false
                }
            })
        }

        // Nested functions are skipped; class expressions carried no extracted
        // hook/JSX metadata in the Babel bridge (always `false`). Leaf expressions
        // fall through to `false`.
        _ => false,
    }
}

/// Search a `ChainElement` (`a?.b`, `a?.()`, ...) for hook calls / JSX, mirroring
/// the Babel `Optional{Member,Call}Expression` traversal. Optional calls never
/// count as hooks, but their callee/args are searched.
fn calls_hooks_or_creates_jsx_in_chain_element(element: &ChainElement) -> bool {
    match element {
        ChainElement::CallExpression(call) => {
            if is_regular_call(call) && expr_is_hook(&call.callee) {
                return true;
            }
            if calls_hooks_or_creates_jsx_in_expr(&call.callee) {
                return true;
            }
            call.arguments.iter().any(|arg| {
                if let Some(arg) = arg.as_expression() {
                    !matches!(
                        arg,
                        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
                    ) && calls_hooks_or_creates_jsx_in_expr(arg)
                } else if let Argument::SpreadElement(s) = arg {
                    calls_hooks_or_creates_jsx_in_expr(&s.argument)
                } else {
                    false
                }
            })
        }
        ChainElement::StaticMemberExpression(m) => calls_hooks_or_creates_jsx_in_expr(&m.object),
        ChainElement::ComputedMemberExpression(m) => {
            calls_hooks_or_creates_jsx_in_expr(&m.object)
                || calls_hooks_or_creates_jsx_in_expr(&m.expression)
        }
        ChainElement::PrivateFieldExpression(m) => calls_hooks_or_creates_jsx_in_expr(&m.object),
        ChainElement::TSNonNullExpression(t) => calls_hooks_or_creates_jsx_in_expr(&t.expression),
    }
}

/// Search a member expression (object side) for hook calls / JSX.
fn calls_hooks_or_creates_jsx_in_member(member: &MemberExpression) -> bool {
    match member {
        MemberExpression::StaticMemberExpression(m) => {
            calls_hooks_or_creates_jsx_in_expr(&m.object)
        }
        MemberExpression::ComputedMemberExpression(m) => {
            calls_hooks_or_creates_jsx_in_expr(&m.object)
                || calls_hooks_or_creates_jsx_in_expr(&m.expression)
        }
        MemberExpression::PrivateFieldExpression(m) => {
            calls_hooks_or_creates_jsx_in_expr(&m.object)
        }
    }
}

/// Check if a function body calls hooks or creates JSX.
fn calls_hooks_or_creates_jsx(params: &FormalParameters, body: &FnBody) -> bool {
    // Check default param values (TS traverses the whole function node including params)
    if calls_hooks_or_creates_jsx_in_params(params) {
        return true;
    }
    match body {
        FnBody::Block(block) => calls_hooks_or_creates_jsx_in_stmts(&block.statements),
        FnBody::Expression(expr) => calls_hooks_or_creates_jsx_in_expr(expr),
    }
}

/// Check if any parameter default values contain hooks or JSX.
///
/// Babel traversed the whole function node including params; default values live
/// on `FormalParameter.initializer`, and the binding pattern may itself contain
/// nested defaults.
fn calls_hooks_or_creates_jsx_in_params(params: &FormalParameters) -> bool {
    for param in &params.items {
        if let Some(init) = &param.initializer
            && calls_hooks_or_creates_jsx_in_expr(init)
        {
            return true;
        }
        if calls_hooks_or_creates_jsx_in_binding(&param.pattern) {
            return true;
        }
    }
    if let Some(rest) = &params.rest
        && calls_hooks_or_creates_jsx_in_binding(&rest.rest.argument)
    {
        return true;
    }
    false
}

fn calls_hooks_or_creates_jsx_in_binding(pattern: &BindingPattern) -> bool {
    match pattern {
        BindingPattern::BindingIdentifier(_) => false,
        BindingPattern::ObjectPattern(obj) => {
            obj.properties.iter().any(|p| calls_hooks_or_creates_jsx_in_binding(&p.value))
                || obj
                    .rest
                    .as_ref()
                    .is_some_and(|r| calls_hooks_or_creates_jsx_in_binding(&r.argument))
        }
        BindingPattern::ArrayPattern(arr) => {
            arr.elements
                .iter()
                .filter_map(oxc_ast::ast::ArrayPatternElement::as_binding_pattern)
                .any(calls_hooks_or_creates_jsx_in_binding)
                || arr
                    .rest
                    .as_ref()
                    .is_some_and(|r| calls_hooks_or_creates_jsx_in_binding(&r.argument))
        }
        BindingPattern::AssignmentPattern(assign) => {
            calls_hooks_or_creates_jsx_in_expr(&assign.right)
                || calls_hooks_or_creates_jsx_in_binding(&assign.left)
        }
    }
}

/// Check if a parameter's type annotation is valid for a React component prop.
/// Returns false for primitive type annotations that indicate this is NOT a component.
fn is_valid_props_annotation(type_annotation: Option<&TSTypeAnnotation>) -> bool {
    let Some(annotation) = type_annotation else {
        return true; // No annotation = valid
    };
    // Mirrors the Babel-bridge `babel_ts_type_name` of the param's annotation; the
    // disallowed TS keyword/type set. (Flow types never appear in the oxc AST.)
    !matches!(
        &annotation.type_annotation,
        TSType::TSArrayType(_)
            | TSType::TSBigIntKeyword(_)
            | TSType::TSBooleanKeyword(_)
            | TSType::TSConstructorType(_)
            | TSType::TSFunctionType(_)
            | TSType::TSLiteralType(_)
            | TSType::TSNeverKeyword(_)
            | TSType::TSNumberKeyword(_)
            | TSType::TSStringKeyword(_)
            | TSType::TSSymbolKeyword(_)
            | TSType::TSTupleType(_)
    )
}

/// Check if the function parameters are valid for a React component.
/// Components can have 0 params, 1 param (props), or 2 params (props + ref).
///
/// The Babel reference treated the rest parameter as a trailing `RestElement` in
/// the flat params list; in oxc the rest lives in `params.rest`. So the logical
/// param count is `items.len() + rest.is_some()`.
fn is_valid_component_params(params: &FormalParameters) -> bool {
    let logical_len = params.parameters_count();
    if logical_len == 0 {
        return true;
    }
    if logical_len > 2 {
        return false;
    }
    // First param cannot be a rest element. If there are no `items`, the only param
    // is the rest -> invalid.
    let Some(first) = params.items.first() else {
        return false;
    };
    // Check type annotation on first param.
    if !is_valid_props_annotation(first.type_annotation.as_deref()) {
        return false;
    }
    if logical_len == 1 {
        return true;
    }
    // Second param: either a second `item` or the rest. The rest is not an
    // identifier, so it never looks like a ref.
    match params.items.get(1) {
        Some(second) => match &second.pattern {
            BindingPattern::BindingIdentifier(id) => {
                id.name.contains("ref") || id.name.contains("Ref")
            }
            _ => false,
        },
        None => false,
    }
}

// -----------------------------------------------------------------------
// Unified function body type for traversal
// -----------------------------------------------------------------------

/// Abstraction over function body types to simplify traversal code
enum FnBody<'a> {
    Block(&'a FunctionBody<'a>),
    Expression(&'a Expression<'a>),
}

// -----------------------------------------------------------------------
// Function type detection
// -----------------------------------------------------------------------

/// Determine the React function type for a function, given the compilation mode
/// and the function's name and context.
///
/// This is the Rust equivalent of `getReactFunctionType` in Program.ts.
#[allow(clippy::too_many_arguments)]
fn get_react_function_type(
    name: Option<&str>,
    params: &FormalParameters,
    body: &FnBody,
    span: Span,
    body_directives: &[Directive<'_>],
    is_declaration: bool,
    parent_callee_name: Option<&str>,
    opts: &PluginOptions,
    is_component_declaration: bool,
    is_hook_declaration: bool,
    hook_checker: &mut HookCallChecker<'_>,
) -> Option<ReactFunctionType> {
    // Check for opt-in directives in the function body
    if let FnBody::Block(_) = body {
        let opt_in = try_find_directive_enabling_memoization(body_directives, opts);
        if let Ok(Some(_)) = opt_in {
            // If there's an opt-in directive, use name heuristics but fall back to Other
            return Some(
                get_component_or_hook_like(
                    name,
                    params,
                    body,
                    span,
                    parent_callee_name,
                    hook_checker,
                )
                .unwrap_or(ReactFunctionType::Other),
            );
        }
    }

    // Component and hook declarations are known components/hooks
    // (Flow `component Foo() { ... }` and `hook useFoo() { ... }` syntax,
    //  detected via __componentDeclaration / __hookDeclaration from the Hermes parser)
    let component_syntax_type = if is_declaration {
        if is_component_declaration {
            Some(ReactFunctionType::Component)
        } else if is_hook_declaration {
            Some(ReactFunctionType::Hook)
        } else {
            None
        }
    } else {
        None
    };

    match opts.compilation_mode {
        CompilationMode::Annotation => {
            // opt-ins were checked above
            None
        }
        CompilationMode::Infer => {
            // Check if this is a component or hook-like function
            component_syntax_type.or_else(|| {
                get_component_or_hook_like(
                    name,
                    params,
                    body,
                    span,
                    parent_callee_name,
                    hook_checker,
                )
            })
        }
        CompilationMode::Syntax => {
            // In syntax mode, only compile declared components/hooks
            component_syntax_type
        }
        CompilationMode::All => Some(
            get_component_or_hook_like(name, params, body, span, parent_callee_name, hook_checker)
                .unwrap_or(ReactFunctionType::Other),
        ),
    }
}

/// Determine if a function looks like a React component or hook based on
/// naming conventions and code patterns.
///
/// Adapted from the ESLint rule at
/// https://github.com/facebook/react/blob/main/packages/eslint-plugin-react-hooks/src/RulesOfHooks.js
fn get_component_or_hook_like(
    name: Option<&str>,
    params: &FormalParameters,
    body: &FnBody,
    span: Span,
    parent_callee_name: Option<&str>,
    hook_checker: &mut HookCallChecker<'_>,
) -> Option<ReactFunctionType> {
    if let Some(fn_name) = name {
        if is_component_name(fn_name) {
            // Check if it actually looks like a component
            let is_component = is_valid_component_params(params)
                && hook_checker.calls_hooks_or_creates_jsx(params, body, span)
                && !returns_non_node_fn(body);
            return if is_component { Some(ReactFunctionType::Component) } else { None };
        } else if is_hook_name(fn_name) {
            // Hooks have hook invocations or JSX, but can take any # of arguments
            return if hook_checker.calls_hooks_or_creates_jsx(params, body, span) {
                Some(ReactFunctionType::Hook)
            } else {
                None
            };
        }
    }

    // For unnamed functions, check if they are forwardRef/memo callbacks
    if let Some(callee_name) = parent_callee_name
        && (callee_name == "forwardRef" || callee_name == "memo")
    {
        return if hook_checker.calls_hooks_or_creates_jsx(params, body, span) {
            Some(ReactFunctionType::Component)
        } else {
            None
        };
    }

    None
}

/// Extract the callee name from a CallExpression if it's a React API call
/// (forwardRef, memo, React.forwardRef, React.memo).
pub fn react_wrapper_callee_name<'ast>(callee: &Expression<'ast>) -> Option<&'ast str> {
    match callee {
        Expression::Identifier(id) => {
            if id.name == "forwardRef" || id.name == "memo" {
                Some(id.name.as_str())
            } else {
                None
            }
        }
        Expression::StaticMemberExpression(member) => {
            if let Expression::Identifier(obj) = &member.object
                && obj.name == "React"
                && (member.property.name == "forwardRef" || member.property.name == "memo")
            {
                return Some(member.property.name.as_str());
            }
            None
        }
        _ => None,
    }
}

// -----------------------------------------------------------------------
// Error handling
// -----------------------------------------------------------------------

/// Push a failed compilation attempt's diagnostics onto the accumulator.
fn log_error(err: &Diagnostics, fn_span: Option<Span>, diagnostics: &mut Diagnostics) {
    // Detect simulated unknown exception (throwUnknownException__testonly). In TS,
    // exceptions that are not compiler errors surface as a pipeline error carrying
    // the error message rather than a per-detail compiler error.
    let is_simulated_unknown = err.len() == 1 && err.iter().all(diagnostics::is_unexpected_error);
    if is_simulated_unknown {
        diagnostics.push(diagnostics::pipeline_error(fn_span));
        return;
    }

    for diagnostic in err {
        diagnostics.push(with_fallback_label(diagnostic, fn_span));
    }
}

/// Handle an error according to the panicThreshold setting.
/// Returns Some(CompileResult::Fatal) if the error should be surfaced as fatal,
/// otherwise returns None (error was logged only).
fn handle_error<'a>(
    err: &Diagnostics,
    fn_span: Option<Span>,
    panic_threshold: PanicThreshold,
    diagnostics: &mut Diagnostics,
) -> Option<CompileResult<'a>> {
    // Log the error
    log_error(err, fn_span, diagnostics);

    if should_panic(err, panic_threshold) {
        // The per-detail diagnostics were already pushed by `log_error`; the fatal
        // result just carries them. (The old JS-shim summary is dropped.)
        Some(CompileResult::Fatal { diagnostics: std::mem::take(diagnostics) })
    } else {
        None
    }
}

// -----------------------------------------------------------------------
// Compilation pipeline
// -----------------------------------------------------------------------

/// Attempt to compile a single function.
///
/// Returns `CodegenFunction` on success or the failed attempt's diagnostics.
/// Debug log entries are accumulated on `context.debug_logs`.
#[allow(clippy::too_many_arguments)]
fn try_compile_function<'a, const EMIT: bool>(
    ast: &AstBuilder<'a>,
    source: &CompileSource<'_, 'a>,
    scope: &ScopeResolver<'_>,
    output_mode: CompilerOutputMode,
    template: &CompiledEnvironmentTemplate<'_>,
    context: &mut ProgramContext<'a>,
    workspace: &mut CompilerWorkspace,
) -> Result<FunctionCompile<'a>, Diagnostics> {
    // Check for suppressions that affect this function before entering the pipeline.
    if let (Some(start), Some(end)) = (source.fn_start, source.fn_end) {
        let affecting = filter_suppressions_that_affect_function(&context.suppressions, start, end);
        if !affecting.is_empty() {
            return Err(suppressions_to_diagnostics(&affecting, context.source_text));
        }
    }

    // Run the compilation pipeline directly on the oxc function node discovered
    // during the program walk.
    pipeline::compile_fn::<EMIT>(
        ast,
        &source.fn_node,
        scope,
        source.fn_type,
        output_mode,
        template,
        context,
        workspace,
    )
}

/// Build the function declaration used to analyse an outlined component. Outlined functions are
/// emitted as declarations regardless of the kind of the original function, matching Babel's
/// `insertNewOutlinedFunctionNode`.
fn outlined_function_declaration<'a>(
    ast: &AstBuilder<'a>,
    codegen_fn: &CodegenFunction<'a>,
) -> Statement<'a> {
    let allocator = ast.allocator();
    let function = Function::boxed(
        codegen_fn.span.unwrap_or_default(),
        FunctionType::FunctionDeclaration,
        codegen_fn.id.clone_in(allocator),
        codegen_fn.generator,
        codegen_fn.is_async,
        false,
        None,
        None,
        codegen_fn.params.clone_in(allocator),
        None,
        Some(codegen_fn.body.clone_in(allocator)),
        ast,
    );
    Statement::FunctionDeclaration(function)
}

struct OutlinedNode<'a> {
    outlined: Option<OutlinedFunction<'a>>,
    children: Vec<usize>,
}

fn outlined_compile_source<'b, 'a>(
    function: &'b Function<'a>,
    fn_type: ReactFunctionType,
) -> CompileSource<'b, 'a> {
    let span = function.span;
    CompileSource {
        kind: CompileSourceKind::Outlined,
        original_kind: OriginalFnKind::FunctionDeclaration,
        fn_start: Some(span.start),
        fn_end: Some(span.end),
        fn_scope_id: function.scope_id.get().expect("outlined function should have a scope"),
        fn_type,
        fn_node: FunctionNode::Function(function),
        body_directives: function.body.as_deref().map_or(&[][..], |b| b.directives.as_slice()),
    }
}

/// Queue outlined functions back through [`process_fn`], as in `Program.ts`.
///
/// Babel updates scopes as it inserts a `NodePath`. Oxc semantics are immutable, so each FIFO
/// generation is represented by one temporary program and one shared semantic build. The small
/// node forest records where newly outlined functions were inserted so it can be flattened back
/// into the codegen results after the queue is empty.
#[allow(clippy::result_large_err, clippy::too_many_arguments)]
fn compile_outlined_functions<'a, 'b, 'p, 's, const EMIT: bool>(
    ast: &AstBuilder<'a>,
    compiled_fns: &mut [CompiledFunction<'a, 'b, 'p, 's>],
    original_scope: &ScopeResolver<'_>,
    source_type: SourceType,
    output_mode: CompilerOutputMode,
    template: &CompiledEnvironmentTemplate<'_>,
    context: &mut ProgramContext<'a>,
    workspace: &mut CompilerWorkspace,
) -> Result<(), CompileResult<'a>> {
    let mut nodes = Vec::new();
    let mut roots = vec![Vec::new(); compiled_fns.len()];
    let mut queue = Vec::new();
    for (compiled, roots) in compiled_fns.iter_mut().zip(&mut roots) {
        for outlined in std::mem::take(&mut compiled.codegen_fn.outlined) {
            let should_compile = outlined.fn_type.is_some();
            let index = nodes.len();
            nodes.push(OutlinedNode { outlined: Some(outlined), children: Vec::new() });
            roots.push(index);
            if should_compile {
                queue.push(index);
            }
        }
    }

    if !queue.is_empty() {
        // Recursive compilation builds a fresh Semantic for outlined declarations
        // only, so materialize original file symbols into `context` first.
        context.init_from_scope(original_scope);
    }

    'queue: while !queue.is_empty() {
        let mut body = ArenaVec::with_capacity_in(queue.len(), ast);
        for &index in &queue {
            let outlined = nodes[index].outlined.as_ref().unwrap();
            body.push(outlined_function_declaration(ast, &outlined.func));
        }
        let program = Program::new(SPAN, source_type, context.source_text, [], None, [], body, ast);
        let semantic_ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
        if !semantic_ret.diagnostics.is_empty() {
            if let Some(result) = handle_error(
                &semantic_ret.diagnostics,
                None,
                context.opts.panic_threshold,
                &mut context.diagnostics,
            ) {
                return Err(result);
            }
            break 'queue;
        }
        let semantic = semantic_ret.semantic;
        let scope = ScopeResolver::new(&semantic);
        let sources = program
            .body
            .iter()
            .zip(&queue)
            .map(|(statement, &index)| {
                let Statement::FunctionDeclaration(function) = statement else { unreachable!() };
                let fn_type = nodes[index].outlined.as_ref().unwrap().fn_type.unwrap();
                outlined_compile_source(function, fn_type)
            })
            .collect::<Vec<_>>();
        let mut results = Vec::with_capacity(sources.len());
        for source in &sources {
            results.push(process_fn::<EMIT>(
                ast,
                source,
                &scope,
                output_mode,
                template,
                context,
                workspace,
                None,
            ));
        }

        let mut next_queue = Vec::new();
        for (index, result) in queue.into_iter().zip(results) {
            let nested = match result {
                Ok(Some(mut compiled)) => {
                    let nested = std::mem::take(&mut compiled.outlined);
                    let outlined = nodes[index].outlined.as_mut().unwrap();
                    outlined.fn_type = None;
                    outlined.func = compiled;
                    nested
                }
                Ok(None) => {
                    nodes[index].outlined.as_mut().unwrap().fn_type = None;
                    Vec::new()
                }
                Err(result) => return Err(result),
            };
            for outlined in nested {
                let should_compile = outlined.fn_type.is_some();
                let child = nodes.len();
                nodes.push(OutlinedNode { outlined: Some(outlined), children: Vec::new() });
                nodes[index].children.push(child);
                if should_compile {
                    next_queue.push(child);
                }
            }
        }
        queue = next_queue;
    }

    for (compiled, roots) in compiled_fns.iter_mut().zip(roots) {
        let mut stack = roots.into_iter().rev().collect::<Vec<_>>();
        while let Some(index) = stack.pop() {
            let node = &mut nodes[index];
            stack.extend(std::mem::take(&mut node.children).into_iter().rev());
            compiled.codegen_fn.outlined.push(node.outlined.take().unwrap());
        }
    }
    Ok(())
}

/// Process a single function: check directives, attempt compilation, handle results.
///
/// Returns `Ok(Some(codegen_fn))` when the function was compiled and should be applied,
/// `Ok(None)` when the function was skipped or lint-only,
/// or `Err(CompileResult)` if a fatal error should short-circuit the program.
#[allow(clippy::result_large_err, clippy::too_many_arguments)]
fn process_fn<'a, const EMIT: bool>(
    ast: &AstBuilder<'a>,
    source: &CompileSource<'_, 'a>,
    scope: &ScopeResolver<'_>,
    output_mode: CompilerOutputMode,
    template: &CompiledEnvironmentTemplate<'_>,
    context: &mut ProgramContext<'a>,
    workspace: &mut CompilerWorkspace,
    mut outcomes: Option<&mut Vec<FunctionCompilationOutcome>>,
) -> Result<Option<CodegenFunction<'a>>, CompileResult<'a>> {
    let diagnostic_span = Some(source.fn_node.diagnostic_span());
    // Parse directives from the function body
    let opt_in_result =
        try_find_directive_enabling_memoization(source.body_directives, &context.opts);
    let opt_out = find_directive_disabling_memoization(
        source.body_directives.iter().filter_map(|directive| directive.expression.value.as_str()),
        context.opts.custom_opt_out_directives.as_deref(),
    );

    let explicit_opt_out = if context.has_module_scope_opt_out {
        Some("Module opt-out directive")
    } else if context.opts.ignore_use_no_forget {
        None
    } else {
        opt_out
    };
    let mut report = |kind, reason: Option<&str>, memo_slots| {
        if let Some(outcomes) = &mut outcomes
            && let (Some(start), Some(end)) = (source.fn_start, source.fn_end)
        {
            let (kind, reason, memo_slots) = explicit_opt_out
                .map_or((kind, reason, memo_slots), |directive| {
                    (FunctionCompilationOutcomeKind::OptedOut, Some(directive), None)
                });
            outcomes.push(FunctionCompilationOutcome {
                span: Span::new(start, end),
                kind,
                reason: reason.map(str::to_owned),
                memo_slots,
            });
        }
    };

    // If parsing opt-in directive fails, handle the error and skip
    let opt_in = match opt_in_result {
        Ok(d) => d,
        Err(err) => {
            report(
                FunctionCompilationOutcomeKind::Bailout,
                err.iter().next().map(|diagnostic| diagnostic.message.as_ref()),
                None,
            );
            // Apply panic threshold logic (same as compilation errors)
            if let Some(result) = handle_error(
                &err,
                diagnostic_span,
                context.opts.panic_threshold,
                &mut context.diagnostics,
            ) {
                return Err(result);
            }
            return Ok(None);
        }
    };

    // Attempt compilation
    let compile_result =
        try_compile_function::<EMIT>(ast, source, scope, output_mode, template, context, workspace);

    match compile_result {
        Err(err) => {
            report(
                FunctionCompilationOutcomeKind::Bailout,
                err.iter().next().map(|diagnostic| diagnostic.message.as_ref()),
                None,
            );
            if opt_out.is_some() {
                // If there's an opt-out, just log the error (don't escalate)
                log_error(&err, diagnostic_span, &mut context.diagnostics);
            } else {
                // Apply panic threshold logic
                if let Some(result) = handle_error(
                    &err,
                    diagnostic_span,
                    context.opts.panic_threshold,
                    &mut context.diagnostics,
                ) {
                    return Err(result);
                }
            }
            Ok(None)
        }
        Ok(FunctionCompile::Skipped(reason)) => {
            report(FunctionCompilationOutcomeKind::Skipped, Some(reason), None);
            Ok(None)
        }
        Ok(FunctionCompile::Analyzed) => {
            report(FunctionCompilationOutcomeKind::Analyzed, None, None);
            Ok(None)
        }
        Ok(FunctionCompile::Compiled(codegen_fn)) => {
            // Functions opted out via directive are skipped; nothing to emit.
            if !context.opts.ignore_use_no_forget && opt_out.is_some() {
                report(FunctionCompilationOutcomeKind::OptedOut, opt_out, None);
                // Do NOT register the memo cache import here — it is registered in
                // apply_compiled_functions() only for functions actually applied.
                return Ok(None);
            }

            // Check module scope opt-out
            if context.has_module_scope_opt_out {
                report(FunctionCompilationOutcomeKind::OptedOut, None, None);
                return Ok(None);
            }

            // Check output mode — lint mode doesn't apply compiled functions
            if output_mode == CompilerOutputMode::Lint {
                report(FunctionCompilationOutcomeKind::Analyzed, None, None);
                return Ok(None);
            }

            // Check annotation mode
            if context.opts.compilation_mode == CompilationMode::Annotation && opt_in.is_none() {
                report(
                    FunctionCompilationOutcomeKind::Skipped,
                    Some("Missing opt-in directive"),
                    None,
                );
                return Ok(None);
            }

            report(
                FunctionCompilationOutcomeKind::Compiled,
                None,
                Some(codegen_fn.memo_slots_used),
            );
            Ok(Some(codegen_fn))
        }
    }
}

// -----------------------------------------------------------------------
// Function discovery
// -----------------------------------------------------------------------

/// Get the variable declarator name (for inferring function names from
/// `const Foo = () => {}`).
fn get_declarator_name<'ast>(decl: &VariableDeclarator<'ast>) -> Option<&'ast str> {
    match &decl.id {
        BindingPattern::BindingIdentifier(id) => Some(id.name.as_str()),
        _ => None,
    }
}

// -----------------------------------------------------------------------
// SIMD non-JSX hook call pre-filter (`FileHookSignal`)
// -----------------------------------------------------------------------

const MAX_HOOK_OFFSETS: usize = 8;

/// Summary of plausible hook-call byte offsets in a non-JSX file.
///
/// Computed lazily only once candidate AST bodies in a non-JSX file exceed the
/// adaptive threshold `max(source.len() / 2, 16 KiB)`, avoiding raw-text scan
/// overhead on large files whose candidate bodies are small.
enum FileHookSignal {
    Unchecked,
    None,
    Offsets { offsets: [u32; MAX_HOOK_OFFSETS], len: u8 },
    Unbounded,
}

impl FileHookSignal {
    #[inline]
    fn may_have_hook_in_span(&self, span: Span) -> bool {
        match self {
            Self::None => false,
            Self::Offsets { offsets, len } => {
                offsets[..usize::from(*len)].iter().any(|&pos| pos >= span.start && pos < span.end)
            }
            Self::Unchecked | Self::Unbounded => true,
        }
    }
}

struct HookCallChecker<'src> {
    source_text: &'src str,
    is_jsx: bool,
    hook_scan_threshold: usize,
    ast_scan_bytes: usize,
    signal: FileHookSignal,
}

impl<'src> HookCallChecker<'src> {
    fn new(source_text: &'src str, is_jsx: bool) -> Self {
        Self {
            source_text,
            is_jsx,
            hook_scan_threshold: (source_text.len() / 2).max(16 * 1024),
            ast_scan_bytes: 0,
            signal: FileHookSignal::Unchecked,
        }
    }

    fn calls_hooks_or_creates_jsx(
        &mut self,
        params: &FormalParameters,
        body: &FnBody,
        fn_span: Span,
    ) -> bool {
        if !self.is_jsx {
            let fn_len =
                usize::try_from(fn_span.end.saturating_sub(fn_span.start)).unwrap_or(usize::MAX);
            if matches!(self.signal, FileHookSignal::Unchecked)
                && self.ast_scan_bytes.saturating_add(fn_len) >= self.hook_scan_threshold
            {
                self.signal = scan_non_jsx_hook_call_offsets(self.source_text);
            }
            if !self.signal.may_have_hook_in_span(fn_span) {
                return false;
            }
            self.ast_scan_bytes = self.ast_scan_bytes.saturating_add(fn_len);
        }
        calls_hooks_or_creates_jsx(params, body)
    }
}

#[inline]
fn is_js_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80
}

#[inline]
fn is_ascii_js_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c)
}

#[inline]
fn hex_digit_value(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some(u32::from(b - b'0')),
        b'a'..=b'f' => Some(u32::from(b - b'a' + 10)),
        b'A'..=b'F' => Some(u32::from(b - b'A' + 10)),
        _ => None,
    }
}

/// Decode a JS `\uXXXX` or `\u{...}` unicode escape starting at `slash_u_pos`,
/// returning `(codepoint, next_byte_index)`.
fn decode_unicode_escape(bytes: &[u8], slash_u_pos: usize) -> Option<(u32, usize)> {
    if bytes.get(slash_u_pos..slash_u_pos + 2) != Some(b"\\u") {
        return None;
    }
    if bytes.get(slash_u_pos + 2) == Some(&b'{') {
        let mut i = slash_u_pos + 3;
        let mut val = 0u32;
        let mut digits = 0usize;
        while let Some(&b) = bytes.get(i) {
            if b == b'}' {
                return (digits > 0).then_some((val, i + 1));
            }
            let d = hex_digit_value(b)?;
            val = (val << 4) | d;
            if val > 0x10_FFFF {
                return None;
            }
            digits += 1;
            i += 1;
        }
        None
    } else {
        let slice = bytes.get(slash_u_pos + 2..slash_u_pos + 6)?;
        let mut val = 0u32;
        for &b in slice {
            val = (val << 4) | hex_digit_value(b)?;
        }
        Some((val, slash_u_pos + 6))
    }
}

/// Whether `bytes` contains a `\u` escape that could spell part of a hook call's
/// `use[A-Z0-9]` prefix in a callable identifier position (`callee(` / `callee<` /
/// `callee /*...*/ (`).
fn has_callable_hook_unicode_escape(bytes: &[u8]) -> bool {
    for pos in memmem::find_iter(bytes, b"\\u") {
        let Some((cp, mut end)) = decode_unicode_escape(bytes, pos) else {
            continue;
        };
        let is_hook_prefix_char = matches!(cp, 0x75 | 0x73 | 0x65 | 0x41..=0x5A | 0x30..=0x39);
        if !is_hook_prefix_char {
            continue;
        }
        while end < bytes.len() {
            let b = bytes[end];
            if is_js_ident_byte(b) {
                end += 1;
            } else if b == b'\\'
                && let Some((_, next)) = decode_unicode_escape(bytes, end)
            {
                end = next;
            } else {
                break;
            }
        }
        while end < bytes.len() && is_ascii_js_whitespace(bytes[end]) {
            end += 1;
        }
        if let Some(&after) = bytes.get(end)
            && (matches!(after, b'(' | b'<' | b'/') || after >= 0x80)
        {
            return true;
        }
    }
    false
}

/// Whether `bytes[pos..]` (starting at `b"use"`) could be the callee of a
/// non-optional hook `CallExpression` recognized by `expr_is_hook`.
fn is_candidate_hook_call_at(bytes: &[u8], pos: usize) -> bool {
    let Some(&fourth) = bytes.get(pos + 3) else {
        return false;
    };
    if !(fourth.is_ascii_uppercase() || fourth.is_ascii_digit()) {
        return false;
    }
    if pos > 0 && bytes[pos - 1] < 0x80 && is_js_ident_byte(bytes[pos - 1]) {
        return false;
    }

    let mut end = pos + 4;
    while end < bytes.len() {
        let b = bytes[end];
        if is_js_ident_byte(b) {
            end += 1;
        } else if b == b'\\'
            && let Some((_, next)) = decode_unicode_escape(bytes, end)
        {
            end = next;
        } else {
            break;
        }
    }
    while end < bytes.len() && is_ascii_js_whitespace(bytes[end]) {
        end += 1;
    }
    let Some(&after) = bytes.get(end) else {
        return false;
    };
    matches!(after, b'(' | b'<' | b'/') || after >= 0x80
}

/// Scan non-JSX source text with SIMD `memmem` for candidate hook call byte
/// offsets. Conservatively returns [`FileHookSignal::Unbounded`] if any unicode
/// escape appears in a callable hook-prefix position or more than
/// [`MAX_HOOK_OFFSETS`] candidates exist.
fn scan_non_jsx_hook_call_offsets(source: &str) -> FileHookSignal {
    let bytes = source.as_bytes();
    if has_callable_hook_unicode_escape(bytes) {
        return FileHookSignal::Unbounded;
    }

    let mut offsets = [0u32; MAX_HOOK_OFFSETS];
    let mut len = 0usize;
    for pos in memmem::find_iter(bytes, b"use") {
        if !is_candidate_hook_call_at(bytes, pos) {
            continue;
        }
        let Ok(offset) = u32::try_from(pos) else {
            return FileHookSignal::Unbounded;
        };
        if len >= MAX_HOOK_OFFSETS {
            return FileHookSignal::Unbounded;
        }
        offsets[len] = offset;
        len += 1;
    }

    if len == 0 {
        FileHookSignal::None
    } else {
        #[allow(clippy::cast_possible_truncation)]
        FileHookSignal::Offsets { offsets, len: len as u8 }
    }
}

/// Cheap, sound SIMD prefilter checking whether `source` could contain any
/// React hook call (`use[A-Z0-9](...)` or `PascalCase.use[A-Z0-9](...)`).
///
/// Never produces false negatives; used by Oxlint's file gate to reject
/// non-React files before invoking `oxc_react_compiler::lint`.
pub fn source_may_contain_hook_call(source: &str) -> bool {
    let bytes = source.as_bytes();
    if memmem::find_iter(bytes, b"use").any(|pos| is_candidate_hook_call_at(bytes, pos)) {
        return true;
    }
    has_callable_hook_unicode_escape(bytes)
}

// -----------------------------------------------------------------------
// Single-pass semantic candidate discovery + span-pruned AST fetcher
// -----------------------------------------------------------------------

struct CandidateScope {
    scope_id: ScopeId,
    span: Span,
    fn_type: ReactFunctionType,
    original_kind: OriginalFnKind,
}

/// Whether `scope_id` sits at program scope under `CompilationMode::All` rules
/// (mirroring `DiscoveryWalker`'s `scope_stack.len() <= 2`, where `WithStatement`
/// does not push a scope).
fn is_program_scope_in_all_mode(scoping: &Scoping, scope_id: ScopeId) -> bool {
    let root = scoping.root_scope_id();
    let Some(mut parent) = scoping.scope_parent_id(scope_id) else {
        return false;
    };
    while scoping.scope_flags(parent).contains(ScopeFlags::With) {
        let Some(next) = scoping.scope_parent_id(parent) else {
            return false;
        };
        parent = next;
    }
    parent == root
}

/// The `const Foo = <fn>` name for a function/arrow node, ignoring any parenthesis
/// nodes between the function and declarator.
fn declarator_name_for<'a>(nodes: &AstNodes<'a>, mut node_id: NodeId) -> Option<&'a str> {
    let mut child_addr = nodes.get_node(node_id).address();
    loop {
        let parent_id = nodes.parent_id(node_id);
        if parent_id == node_id {
            return None;
        }
        let parent = nodes.get_node(parent_id);
        match parent.kind() {
            AstKind::ParenthesizedExpression(_) => {
                node_id = parent_id;
                child_addr = parent.address();
            }
            AstKind::VariableDeclarator(decl)
                if decl.init.as_ref().is_some_and(|init| init.address() == child_addr) =>
            {
                return get_declarator_name(decl);
            }
            _ => return None,
        }
    }
}

/// Enclosing `forwardRef` / `memo` wrapper callee name for a function/arrow
/// node, matching `DiscoveryWalker::current_parent_callee()` exactly.
fn parent_callee_name_for<'a>(nodes: &AstNodes<'a>, mut cur: NodeId) -> Option<&'a str> {
    loop {
        let parent_id = nodes.parent_id(cur);
        if parent_id == cur {
            return None;
        }
        let parent = nodes.get_node(parent_id);
        match parent.kind() {
            AstKind::CallExpression(call) => {
                // Non-optional calls are never direct children of `ChainExpression`.
                // `ChainElement::CallExpression` does not push onto `parent_callee_stack`.
                if is_regular_call(call)
                    || !matches!(nodes.parent_kind(parent_id), AstKind::ChainExpression(_))
                {
                    return react_wrapper_callee_name(&call.callee);
                }
            }
            AstKind::Function(_) => {
                let is_object_method = matches!(
                    nodes.parent_kind(parent_id),
                    AstKind::ObjectMethodProperty(prop) if prop.value.address() == parent.address()
                );
                if !is_object_method {
                    return None;
                }
            }
            AstKind::ArrowFunctionExpression(_) | AstKind::Program(_) => return None,
            _ => {}
        }
        cur = parent_id;
    }
}

/// If `fn_node_id` lies inside a construct that `DiscoveryWalker` does not
/// traverse (or inside a loop expression in `All` mode), returns the outermost
/// skipped construct's span so sibling scopes inside it can be skipped in O(1).
fn skipped_discovery_context_span(
    nodes: &AstNodes<'_>,
    fn_node_id: NodeId,
    is_all_mode: bool,
) -> Option<Span> {
    let mut outermost: Option<Span> = None;
    let mut child_id = fn_node_id;
    let mut child_addr = nodes.get_node(fn_node_id).address();
    loop {
        let parent_id = nodes.parent_id(child_id);
        if parent_id == child_id {
            break;
        }
        let parent = nodes.get_node(parent_id);
        let skipped = match parent.kind() {
            AstKind::Class(c) => Some(c.span),
            AstKind::TSEnumDeclaration(e) => Some(e.span),
            AstKind::TSNamespaceDeclaration(n) => Some(n.span),
            AstKind::TSGlobalDeclaration(g) => Some(g.span),
            AstKind::TSExportAssignment(e) => Some(e.span),
            AstKind::CatchParameter(p) => Some(p.span),
            AstKind::ImportExpression(i) => Some(i.span),
            AstKind::V8IntrinsicExpression(v) => Some(v.span),
            AstKind::AssignmentExpression(a) if a.left.address() == child_addr => {
                Some(a.left.span())
            }
            AstKind::VariableDeclarator(d) if d.id.address() == child_addr => Some(d.id.span()),
            AstKind::ForInStatement(f)
                if f.left.address() == child_addr
                    && !matches!(f.left, ForStatementLeft::VariableDeclaration(_)) =>
            {
                Some(f.left.span())
            }
            AstKind::ForOfStatement(f)
                if f.left.address() == child_addr
                    && !matches!(f.left, ForStatementLeft::VariableDeclaration(_)) =>
            {
                Some(f.left.span())
            }
            AstKind::WhileStatement(w) if is_all_mode && w.test.address() == child_addr => {
                Some(w.test.span())
            }
            AstKind::DoWhileStatement(d) if is_all_mode && d.test.address() == child_addr => {
                Some(d.test.span())
            }
            AstKind::ForInStatement(f) if is_all_mode && f.right.address() == child_addr => {
                Some(f.right.span())
            }
            AstKind::ForOfStatement(f) if is_all_mode && f.right.address() == child_addr => {
                Some(f.right.span())
            }
            AstKind::Program(_) => break,
            _ => None,
        };
        if let Some(span) = skipped {
            outermost = Some(span);
        }
        child_id = parent_id;
        child_addr = parent.address();
    }
    outermost
}

/// Single-pass semantic discovery replacing both `may_have_functions_to_compile`
/// and `DiscoveryWalker`. Performs zero heap allocations when no compilable
/// functions exist in the file.
fn discover_candidate_scopes(
    semantic: &Semantic<'_>,
    program: &Program<'_>,
    opts: &PluginOptions,
) -> Vec<CandidateScope> {
    let scoping = semantic.scoping();
    let nodes = semantic.nodes();
    let root_scope_id = scoping.root_scope_id();
    let is_all_mode = opts.compilation_mode == CompilationMode::All;
    let is_directive_only_mode =
        matches!(opts.compilation_mode, CompilationMode::Annotation | CompilationMode::Syntax);

    let mut candidates = Vec::new();
    let mut skip_span: Option<Span> = None;
    let mut hook_checker = HookCallChecker::new(program.source_text, program.source_type.is_jsx());

    for scope_id in scoping.scope_descendants_from_root() {
        if !scoping.scope_flags(scope_id).is_function() {
            continue;
        }
        if is_all_mode && !is_program_scope_in_all_mode(scoping, scope_id) {
            continue;
        }

        let node_id = scoping.get_node_id(scope_id);
        let node = nodes.get_node(node_id);

        let (params, body, fn_span, body_directives, original_kind, decl_name) = match node.kind() {
            AstKind::Function(func) => {
                let Some(block) = func.body.as_deref() else {
                    continue;
                };
                let (original_kind, decl_name) = match func.r#type {
                    FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction => (
                        OriginalFnKind::FunctionDeclaration,
                        get_function_name_from_id(func.id.as_ref()),
                    ),
                    _ => (OriginalFnKind::FunctionExpression, None),
                };
                (
                    &func.params,
                    FnBody::Block(block),
                    func.span,
                    block.directives.as_slice(),
                    original_kind,
                    decl_name,
                )
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                let (body, directives) = if let Some(expr) = arrow.get_expression() {
                    (FnBody::Expression(expr), &[][..])
                } else {
                    let Some(block) = arrow.get_function_body() else {
                        continue;
                    };
                    (FnBody::Block(block), block.directives.as_slice())
                };
                (
                    &arrow.params,
                    body,
                    arrow.span,
                    directives,
                    OriginalFnKind::ArrowFunctionExpression,
                    None,
                )
            }
            _ => continue,
        };

        if let Some(skip) = skip_span {
            if fn_span.end > fn_span.start && fn_span.start >= skip.start && fn_span.end <= skip.end
            {
                continue;
            }
            if fn_span.start >= skip.end {
                skip_span = None;
            }
        }

        if is_directive_only_mode && body_directives.is_empty() {
            continue;
        }

        // Top-level lowercase `FunctionDeclaration` without directives cannot
        // be a component, hook, or `memo`/`forwardRef` callback in `Infer` mode;
        // reject before touching `nodes.parent_id`.
        if opts.compilation_mode == CompilationMode::Infer
            && original_kind == OriginalFnKind::FunctionDeclaration
            && body_directives.is_empty()
            && decl_name.is_none_or(|n| !is_component_name(n) && !is_hook_name(n))
            && scoping.scope_parent_id(scope_id) == Some(root_scope_id)
        {
            continue;
        }

        // Fetch immediate parent once to fast-skip object methods, class members,
        // and non-wrapper call arguments without repeated `AstNodes` lookups.
        let parent_id = nodes.parent_id(node_id);
        let parent = nodes.get_node(parent_id);
        let parent_kind = parent.kind();
        match parent_kind {
            AstKind::ObjectMethodProperty(prop) if prop.value.address() == node.address() => {
                continue;
            }
            AstKind::MethodDefinition(_)
            | AstKind::PropertyDefinition(_)
            | AstKind::AccessorProperty(_) => {
                if let Some(ctx_span) = skipped_discovery_context_span(nodes, node_id, is_all_mode)
                    && ctx_span.end > ctx_span.start
                    && fn_span.start >= ctx_span.start
                    && fn_span.end <= ctx_span.end
                {
                    skip_span = Some(ctx_span);
                }
                continue;
            }
            _ => {}
        }

        let name = match original_kind {
            OriginalFnKind::FunctionDeclaration => decl_name,
            OriginalFnKind::FunctionExpression | OriginalFnKind::ArrowFunctionExpression => {
                match parent_kind {
                    AstKind::VariableDeclarator(decl) => {
                        if decl.init.as_ref().is_some_and(|init| init.address() == node.address()) {
                            get_declarator_name(decl)
                        } else {
                            continue;
                        }
                    }
                    AstKind::ParenthesizedExpression(_) => declarator_name_for(nodes, parent_id),
                    _ => None,
                }
            }
        };

        // Mode-specific cheap rejection before walking ancestors or function bodies.
        let has_opt_in = !body_directives.is_empty()
            && matches!(
                try_find_directive_enabling_memoization(body_directives, opts),
                Ok(Some(_))
            );

        let mut computed_parent_callee: Option<Option<&str>> = None;
        if opts.compilation_mode == CompilationMode::Infer {
            if !has_opt_in {
                if let Some(fn_name) = name {
                    if is_component_name(fn_name) {
                        if !is_valid_component_params(params) {
                            continue;
                        }
                    } else if !is_hook_name(fn_name) {
                        match parent_kind {
                            AstKind::Program(_)
                            | AstKind::ExportDeclaration(_)
                            | AstKind::ExportDefaultDeclaration(_) => continue,
                            AstKind::CallExpression(call) if is_regular_call(call) => {
                                let callee = react_wrapper_callee_name(&call.callee);
                                if callee.is_none() {
                                    continue;
                                }
                                computed_parent_callee = Some(callee);
                            }
                            _ => {
                                let callee = parent_callee_name_for(nodes, node_id);
                                if callee.is_none() {
                                    continue;
                                }
                                computed_parent_callee = Some(callee);
                            }
                        }
                    }
                } else {
                    match parent_kind {
                        AstKind::Program(_)
                        | AstKind::ExportDeclaration(_)
                        | AstKind::ExportDefaultDeclaration(_) => continue,
                        AstKind::CallExpression(call) if is_regular_call(call) => {
                            let callee = react_wrapper_callee_name(&call.callee);
                            if callee.is_none() {
                                continue;
                            }
                            computed_parent_callee = Some(callee);
                        }
                        _ => {
                            let callee = parent_callee_name_for(nodes, node_id);
                            if callee.is_none() {
                                continue;
                            }
                            computed_parent_callee = Some(callee);
                        }
                    }
                }
            }
        } else if is_directive_only_mode && !has_opt_in {
            continue;
        }

        let is_top_level_unskipped = matches!(parent_kind, AstKind::Program(_))
            || (matches!(
                parent_kind,
                AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_)
            ) && scoping.scope_parent_id(scope_id) == Some(root_scope_id));

        if !is_top_level_unskipped
            && let Some(ctx_span) = skipped_discovery_context_span(nodes, node_id, is_all_mode)
        {
            if ctx_span.end > ctx_span.start
                && fn_span.start >= ctx_span.start
                && fn_span.end <= ctx_span.end
            {
                skip_span = Some(ctx_span);
            }
            continue;
        }

        let parent_callee = match computed_parent_callee {
            Some(callee) => callee,
            None => {
                if name.is_some_and(|n| is_component_name(n) || is_hook_name(n))
                    || is_top_level_unskipped
                {
                    None
                } else if let AstKind::CallExpression(call) = parent_kind
                    && is_regular_call(call)
                {
                    react_wrapper_callee_name(&call.callee)
                } else {
                    parent_callee_name_for(nodes, node_id)
                }
            }
        };

        let fn_type = if has_opt_in || is_all_mode {
            Some(
                get_component_or_hook_like(
                    name,
                    params,
                    &body,
                    fn_span,
                    parent_callee,
                    &mut hook_checker,
                )
                .unwrap_or(ReactFunctionType::Other),
            )
        } else {
            get_react_function_type(
                name,
                params,
                &body,
                fn_span,
                body_directives,
                false,
                parent_callee,
                opts,
                false,
                false,
                &mut hook_checker,
            )
        };
        let Some(fn_type) = fn_type else {
            continue;
        };

        candidates.push(CandidateScope { scope_id, span: fn_span, fn_type, original_kind });
        if fn_span.end > fn_span.start {
            skip_span = Some(fn_span);
        }
    }

    candidates
}

/// Safely recovers `&'b Function<'ast>` / `&'b ArrowFunctionExpression<'ast>`
/// references for pre-discovered [`CandidateScope`]s without `unsafe`, pruning
/// every statement and expression whose span cannot contain the next target.
struct SpanPrunedFetcher<'c, 'b, 'ast> {
    candidates: &'c [CandidateScope],
    next_idx: usize,
    last_end: u32,
    queue: Vec<CompileSource<'b, 'ast>>,
}

impl<'c, 'b, 'ast> SpanPrunedFetcher<'c, 'b, 'ast> {
    fn new(candidates: &'c [CandidateScope]) -> Self {
        let last_end = candidates.iter().map(|c| c.span.end).max().unwrap_or(0);
        Self { candidates, next_idx: 0, last_end, queue: Vec::with_capacity(candidates.len()) }
    }

    #[inline]
    fn should_visit(&self, span: Span) -> bool {
        let Some(target) = self.candidates.get(self.next_idx) else {
            return false;
        };
        if (span.start == 0 && span.end == 0) || target.span.start == target.span.end {
            return true;
        }
        span.end > target.span.start && span.start < self.last_end
    }

    fn walk_program(&mut self, program: &'b Program<'ast>) {
        for stmt in &program.body {
            if self.next_idx >= self.candidates.len() {
                break;
            }
            self.walk_statement(stmt);
        }
    }

    fn walk_block(&mut self, block: &'b BlockStatement<'ast>) {
        if !self.should_visit(block.span) {
            return;
        }
        for stmt in &block.body {
            if self.next_idx >= self.candidates.len() {
                break;
            }
            self.walk_statement(stmt);
        }
    }

    fn walk_function_body_block(&mut self, body: &'b FunctionBody<'ast>) {
        if !self.should_visit(body.span) {
            return;
        }
        for stmt in &body.statements {
            if self.next_idx >= self.candidates.len() {
                break;
            }
            self.walk_statement(stmt);
        }
    }

    fn walk_formal_parameters(&mut self, params: &'b FormalParameters<'ast>) {
        if !self.should_visit(params.span) {
            return;
        }
        for param in &params.items {
            if !self.should_visit(param.span) {
                continue;
            }
            for decorator in &param.decorators {
                self.walk_expression(&decorator.expression);
            }
            self.walk_binding_pattern(&param.pattern);
            if let Some(initializer) = &param.initializer {
                self.walk_expression(initializer);
            }
        }
        if let Some(rest) = &params.rest
            && self.should_visit(rest.span)
        {
            for decorator in &rest.decorators {
                self.walk_expression(&decorator.expression);
            }
            self.walk_binding_pattern(&rest.rest.argument);
        }
    }

    fn walk_binding_pattern(&mut self, pattern: &'b BindingPattern<'ast>) {
        if !self.should_visit(pattern.span()) {
            return;
        }
        match pattern {
            BindingPattern::BindingIdentifier(_) => {}
            BindingPattern::ObjectPattern(object) => {
                for property in &object.properties {
                    if !self.should_visit(property.span) {
                        continue;
                    }
                    if property.key.is_computed() {
                        self.walk_property_key(&property.key);
                    }
                    self.walk_binding_pattern(&property.value);
                }
                if let Some(rest) = &object.rest {
                    self.walk_binding_pattern(&rest.argument);
                }
            }
            BindingPattern::ArrayPattern(array) => {
                for element in array
                    .elements
                    .iter()
                    .filter_map(oxc_ast::ast::ArrayPatternElement::as_binding_pattern)
                {
                    self.walk_binding_pattern(element);
                }
                if let Some(rest) = &array.rest {
                    self.walk_binding_pattern(&rest.argument);
                }
            }
            BindingPattern::AssignmentPattern(assignment) => {
                self.walk_binding_pattern(&assignment.left);
                self.walk_expression(&assignment.right);
            }
        }
    }

    fn walk_statement(&mut self, stmt: &'b Statement<'ast>) {
        if !self.should_visit(stmt.span()) {
            return;
        }
        match stmt {
            Statement::BlockStatement(node) => self.walk_block(node),
            Statement::ReturnStatement(node) => {
                if let Some(arg) = &node.argument {
                    self.walk_expression(arg);
                }
            }
            Statement::ExpressionStatement(node) => self.walk_expression(&node.expression),
            Statement::IfStatement(node) => {
                self.walk_expression(&node.test);
                self.walk_statement(&node.consequent);
                if let Some(alt) = &node.alternate {
                    self.walk_statement(alt);
                }
            }
            Statement::ForStatement(node) => {
                if let Some(init) = &node.init {
                    match init {
                        ForStatementInit::VariableDeclaration(decl) => {
                            self.walk_variable_declaration(decl);
                        }
                        expr => {
                            if let Some(expr) = expr.as_expression() {
                                self.walk_expression(expr);
                            }
                        }
                    }
                }
                if let Some(test) = &node.test {
                    self.walk_expression(test);
                }
                if let Some(update) = &node.update {
                    self.walk_expression(update);
                }
                self.walk_statement(&node.body);
            }
            Statement::WhileStatement(node) => {
                self.walk_expression(&node.test);
                self.walk_statement(&node.body);
            }
            Statement::DoWhileStatement(node) => {
                self.walk_statement(&node.body);
                self.walk_expression(&node.test);
            }
            Statement::ForInStatement(node) => {
                self.walk_for_left(&node.left);
                self.walk_expression(&node.right);
                self.walk_statement(&node.body);
            }
            Statement::ForOfStatement(node) => {
                self.walk_for_left(&node.left);
                self.walk_expression(&node.right);
                self.walk_statement(&node.body);
            }
            Statement::SwitchStatement(node) => {
                self.walk_expression(&node.discriminant);
                for case in &node.cases {
                    if !self.should_visit(case.span) {
                        continue;
                    }
                    if let Some(test) = &case.test {
                        self.walk_expression(test);
                    }
                    for consequent in &case.consequent {
                        self.walk_statement(consequent);
                    }
                }
            }
            Statement::ThrowStatement(node) => self.walk_expression(&node.argument),
            Statement::TryStatement(node) => {
                self.walk_block(&node.block);
                if let Some(handler) = &node.handler {
                    self.walk_block(&handler.body);
                }
                if let Some(finalizer) = &node.finalizer {
                    self.walk_block(finalizer);
                }
            }
            Statement::LabeledStatement(node) => self.walk_statement(&node.body),
            Statement::VariableDeclaration(node) => self.walk_variable_declaration(node),
            Statement::FunctionDeclaration(node) => self.walk_function(node),
            Statement::WithStatement(node) => {
                self.walk_expression(&node.object);
                self.walk_statement(&node.body);
            }
            Statement::ExportDeclaration(node) => self.walk_declaration(&node.declaration),
            Statement::ExportDefaultDeclaration(node) => {
                self.walk_export_default(&node.declaration);
            }
            _ => {}
        }
    }

    fn walk_for_left(&mut self, left: &'b ForStatementLeft<'ast>) {
        if let ForStatementLeft::VariableDeclaration(decl) = left {
            self.walk_variable_declaration(decl);
        }
    }

    fn walk_variable_declaration(&mut self, decl: &'b VariableDeclaration<'ast>) {
        if !self.should_visit(decl.span) {
            return;
        }
        for declarator in &decl.declarations {
            if !self.should_visit(declarator.span) {
                continue;
            }
            if let Some(init) = &declarator.init {
                self.walk_expression(init);
            }
        }
    }

    fn walk_declaration(&mut self, decl: &'b Declaration<'ast>) {
        match decl {
            Declaration::FunctionDeclaration(node) => self.walk_function(node),
            Declaration::VariableDeclaration(node) => self.walk_variable_declaration(node),
            _ => {}
        }
    }

    fn walk_export_default(&mut self, decl: &'b ExportDefaultDeclarationKind<'ast>) {
        match decl {
            ExportDefaultDeclarationKind::FunctionDeclaration(node) => self.walk_function(node),
            other => {
                if let Some(expr) = other.as_expression() {
                    self.walk_expression(expr);
                }
            }
        }
    }

    fn walk_function(&mut self, func: &'b Function<'ast>) {
        if !self.should_visit(func.span) {
            return;
        }
        if let Some(target) = self.candidates.get(self.next_idx)
            && func.scope_id.get() == Some(target.scope_id)
        {
            let body_directives = func.body.as_deref().map_or(&[][..], |b| b.directives.as_slice());
            self.queue.push(CompileSource {
                kind: CompileSourceKind::Original,
                original_kind: target.original_kind,
                fn_start: Some(func.span.start),
                fn_end: Some(func.span.end),
                fn_scope_id: target.scope_id,
                fn_type: target.fn_type,
                fn_node: FunctionNode::Function(func),
                body_directives,
            });
            self.next_idx += 1;
            return;
        }

        self.walk_formal_parameters(&func.params);
        if let Some(body) = &func.body {
            self.walk_function_body_block(body);
        }
    }

    fn walk_arrow(&mut self, arrow: &'b ArrowFunctionExpression<'ast>) {
        if !self.should_visit(arrow.span) {
            return;
        }
        if let Some(target) = self.candidates.get(self.next_idx)
            && arrow.scope_id.get() == Some(target.scope_id)
        {
            let body_directives = if arrow.get_expression().is_some() {
                &[][..]
            } else {
                arrow.get_function_body().map_or(&[][..], |b| b.directives.as_slice())
            };
            self.queue.push(CompileSource {
                kind: CompileSourceKind::Original,
                original_kind: target.original_kind,
                fn_start: Some(arrow.span.start),
                fn_end: Some(arrow.span.end),
                fn_scope_id: target.scope_id,
                fn_type: target.fn_type,
                fn_node: FunctionNode::Arrow(arrow),
                body_directives,
            });
            self.next_idx += 1;
            return;
        }

        self.walk_formal_parameters(&arrow.params);
        if let Some(expression) = arrow.get_expression() {
            self.walk_expression(expression);
        } else if let Some(body) = arrow.get_function_body() {
            self.walk_function_body_block(body);
        }
    }

    fn walk_expression(&mut self, expr: &'b Expression<'ast>) {
        if !self.should_visit(expr.span()) {
            return;
        }
        match expr {
            Expression::FunctionExpression(node) => self.walk_function(node),
            Expression::ArrowFunctionExpression(node) => self.walk_arrow(node),
            Expression::CallExpression(node) => {
                self.walk_expression(&node.callee);
                for arg in &node.arguments {
                    self.walk_argument(arg);
                }
            }
            Expression::ChainExpression(node) => self.walk_chain_element(&node.expression),
            Expression::StaticMemberExpression(node) => self.walk_expression(&node.object),
            Expression::ComputedMemberExpression(node) => {
                self.walk_expression(&node.object);
                self.walk_expression(&node.expression);
            }
            Expression::PrivateFieldExpression(node) => self.walk_expression(&node.object),
            Expression::BinaryExpression(node) => {
                self.walk_expression(&node.left);
                self.walk_expression(&node.right);
            }
            Expression::LogicalExpression(node) => {
                self.walk_expression(&node.left);
                self.walk_expression(&node.right);
            }
            Expression::UnaryExpression(node) => self.walk_expression(&node.argument),
            Expression::UpdateExpression(node) => {
                if let Some(member) = node.argument.as_member_expression() {
                    self.walk_member_expression(member);
                }
            }
            Expression::ConditionalExpression(node) => {
                self.walk_expression(&node.test);
                self.walk_expression(&node.consequent);
                self.walk_expression(&node.alternate);
            }
            Expression::AssignmentExpression(node) => self.walk_expression(&node.right),
            Expression::SequenceExpression(node) => {
                for e in &node.expressions {
                    self.walk_expression(e);
                }
            }
            Expression::ObjectExpression(node) => {
                for prop in &node.properties {
                    self.walk_object_property(prop);
                }
            }
            Expression::ArrayExpression(node) => {
                for el in &node.elements {
                    match el {
                        ArrayExpressionElement::SpreadElement(s) => {
                            self.walk_expression(&s.argument);
                        }
                        ArrayExpressionElement::Elision(_) => {}
                        other => {
                            if let Some(e) = other.as_expression() {
                                self.walk_expression(e);
                            }
                        }
                    }
                }
            }
            Expression::NewExpression(node) => {
                self.walk_expression(&node.callee);
                for arg in &node.arguments {
                    self.walk_argument(arg);
                }
            }
            Expression::TemplateLiteral(node) => {
                for e in &node.expressions {
                    self.walk_expression(e);
                }
            }
            Expression::TaggedTemplateExpression(node) => {
                self.walk_expression(&node.tag);
                for e in &node.quasi.expressions {
                    self.walk_expression(e);
                }
            }
            Expression::AwaitExpression(node) => self.walk_expression(&node.argument),
            Expression::YieldExpression(node) => {
                if let Some(arg) = &node.argument {
                    self.walk_expression(arg);
                }
            }
            Expression::ParenthesizedExpression(node) => self.walk_expression(&node.expression),
            Expression::JSXElement(node) => self.walk_jsx_element(node),
            Expression::JSXFragment(node) => self.walk_jsx_children(&node.children),
            Expression::TSAsExpression(node) => self.walk_expression(&node.expression),
            Expression::TSSatisfiesExpression(node) => self.walk_expression(&node.expression),
            Expression::TSNonNullExpression(node) => self.walk_expression(&node.expression),
            Expression::TSTypeAssertion(node) => self.walk_expression(&node.expression),
            Expression::TSInstantiationExpression(node) => self.walk_expression(&node.expression),
            _ => {}
        }
    }

    fn walk_argument(&mut self, arg: &'b Argument<'ast>) {
        if let Some(expr) = arg.as_expression() {
            self.walk_expression(expr);
        } else if let Argument::SpreadElement(s) = arg {
            self.walk_expression(&s.argument);
        }
    }

    fn walk_member_expression(&mut self, member: &'b MemberExpression<'ast>) {
        match member {
            MemberExpression::StaticMemberExpression(m) => self.walk_expression(&m.object),
            MemberExpression::ComputedMemberExpression(m) => {
                self.walk_expression(&m.object);
                self.walk_expression(&m.expression);
            }
            MemberExpression::PrivateFieldExpression(m) => self.walk_expression(&m.object),
        }
    }

    fn walk_chain_element(&mut self, element: &'b ChainElement<'ast>) {
        match element {
            ChainElement::CallExpression(node) => {
                self.walk_expression(&node.callee);
                for arg in &node.arguments {
                    self.walk_argument(arg);
                }
            }
            ChainElement::StaticMemberExpression(m) => self.walk_expression(&m.object),
            ChainElement::ComputedMemberExpression(m) => {
                self.walk_expression(&m.object);
                self.walk_expression(&m.expression);
            }
            ChainElement::PrivateFieldExpression(m) => self.walk_expression(&m.object),
            ChainElement::TSNonNullExpression(t) => self.walk_expression(&t.expression),
        }
    }

    fn walk_object_property(&mut self, prop: &'b ObjectPropertyKind<'ast>) {
        if !self.should_visit(prop.span()) {
            return;
        }
        match prop {
            ObjectPropertyKind::SpreadProperty(s) => self.walk_expression(&s.argument),
            ObjectPropertyKind::ObjectProperty(p) => {
                if p.key.is_computed() {
                    self.walk_property_key(&p.key);
                }
                self.walk_expression(&p.value);
            }
            ObjectPropertyKind::MethodProperty(p) => {
                if p.key.is_computed() {
                    self.walk_property_key(&p.key);
                }
                let func = &p.value;
                if self.should_visit(func.span) {
                    self.walk_formal_parameters(&func.params);
                    if let Some(body) = &func.body {
                        self.walk_function_body_block(body);
                    }
                }
            }
        }
    }

    fn walk_property_key(&mut self, key: &'b PropertyKey<'ast>) {
        if let Some(expr) = key.as_expression() {
            self.walk_expression(expr);
        }
    }

    fn walk_jsx_element(&mut self, node: &'b JSXElement<'ast>) {
        if !self.should_visit(node.span) {
            return;
        }
        for attr in &node.opening_element.attributes {
            match attr {
                JSXAttributeItem::Attribute(a) => {
                    if let Some(value) = &a.value {
                        match value {
                            JSXAttributeValue::ExpressionContainer(c) => self.walk_jsx_container(c),
                            JSXAttributeValue::Element(el) => self.walk_jsx_element(el),
                            JSXAttributeValue::Fragment(f) => self.walk_jsx_children(&f.children),
                            JSXAttributeValue::StringLiteral(_) => {}
                        }
                    }
                }
                JSXAttributeItem::SpreadAttribute(a) => self.walk_expression(&a.argument),
            }
        }
        self.walk_jsx_children(&node.children);
    }

    fn walk_jsx_children(&mut self, children: &'b ArenaVec<'ast, JSXChild<'ast>>) {
        for child in children {
            match child {
                JSXChild::Element(el) => self.walk_jsx_element(el),
                JSXChild::Fragment(f) => self.walk_jsx_children(&f.children),
                JSXChild::ExpressionContainer(c) => self.walk_jsx_container(c),
                JSXChild::Spread(s) => self.walk_expression(&s.expression),
                JSXChild::Text(_) => {}
            }
        }
    }

    fn walk_jsx_container(&mut self, container: &'b JSXExpressionContainer<'ast>) {
        if let Some(expr) = container.expression.as_expression() {
            self.walk_expression(expr);
        }
    }
}

fn fetch_compile_sources<'b, 'ast>(
    program: &'b Program<'ast>,
    mut candidates: Vec<CandidateScope>,
) -> Vec<CompileSource<'b, 'ast>> {
    if candidates.windows(2).any(|w| w[0].span.start > w[1].span.start) {
        candidates.sort_by_key(|c| c.span.start);
    }
    let mut fetcher = SpanPrunedFetcher::new(&candidates);
    fetcher.walk_program(program);
    debug_assert_eq!(
        fetcher.next_idx,
        candidates.len(),
        "SpanPrunedFetcher missed candidate(s): fetched {} of {}",
        fetcher.next_idx,
        candidates.len()
    );
    fetcher.queue
}

struct CompiledFunction<'a, 'b, 'p, 's> {
    kind: CompileSourceKind,
    source: &'s CompileSource<'b, 'p>,
    codegen_fn: CodegenFunction<'a>,
}

/// The type of the original function node, used to determine what kind of
/// replacement node to create.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OriginalFnKind {
    FunctionDeclaration,
    FunctionExpression,
    ArrowFunctionExpression,
}

// =============================================================================
// oxc transform
//
// Rewrites the oxc `Program` in place by substituting each compiled oxc function
// (from codegen) for its original — matched by the original function's scope —
// applying gating, inserting outlined functions, and adding the memo-cache /
// gating imports.
// =============================================================================

/// An owned, oxc-shaped compiled function ready to substitute into the program.
struct OxcReplacement<'a> {
    fn_scope_id: ScopeId,
    fn_span: Span,
    original_kind: OriginalFnKind,
    codegen_fn: CodegenFunction<'a>,
    gating: Option<GatingConfig>,
    referenced_before_declaration: bool,
}

/// The owned output of a [`compile`](crate::compile) that produced changes:
/// everything the transform phase needs, carrying only the arena lifetime — no
/// borrows of the input `Program` or `Semantic` — so the caller can drop its
/// `Semantic` (and with it the shared borrow of the program) before mutating.
pub struct CompileOutput<'a> {
    replacements: Vec<OxcReplacement<'a>>,
    context: ProgramContext<'a>,
}

impl<'a> CompileOutput<'a> {
    /// Rewrite `program` in place: substitute each original function with its
    /// memoized version (matched by the `scope_id` cells populated when the
    /// caller built `Semantic`), insert outlined declarations, add the required
    /// imports, and drop comments left dangling inside replaced functions.
    ///
    /// `program` must be the same, unmodified program [`compile`](crate::compile)
    /// saw. Afterwards any previously computed `Semantic`/`Scoping` is stale.
    pub fn transform(self, program: &mut Program<'a>) {
        let CompileOutput { replacements, mut context } = self;
        let ast = AstBuilder::from_program(context.allocator(), program);
        ox_transform_program(&ast, program, replacements, &mut context);
        // Diagnostics were extracted at the end of compilation; nothing in the
        // transform phase may add more.
        debug_assert!(context.diagnostics.is_empty());
        prune_inner_comments(program);
    }
}

/// Drop comments left dangling by compilation.
///
/// Rewritten functions may no longer contain the statements comments were attached to.
fn prune_inner_comments(program: &mut Program<'_>) {
    if program.comments.is_empty() {
        return;
    }
    let mut top_level_starts =
        FxHashSet::with_capacity_and_hasher(program.body.len() + 1, Default::default());
    top_level_starts.insert(0u32);
    for stmt in &program.body {
        let start = stmt.span().start;
        if start > 0 {
            top_level_starts.insert(start);
        }
    }
    program.comments.retain(|comment| top_level_starts.contains(&comment.attached_to));
}

/// Copy the TS metadata (type annotation, decorators, optional/modifier flags)
/// from a function's original parameters onto the compiled replacement parameters,
/// matched positionally. Mirrors the Babel reference's signature restoration for
/// functions that are not memoized: the parameter bindings are unchanged, so their
/// types carry through. The compiled params (from codegen) never carry types.
fn copy_param_ts_metadata<'a>(
    allocator: &'a oxc_allocator::Allocator,
    new_params: &mut FormalParameters<'a>,
    source_params: &FormalParameters<'a>,
) {
    for (param, source) in new_params.items.iter_mut().zip(source_params.items.iter()) {
        param.decorators = source.decorators.clone_in_with_semantic_ids(allocator);
        param.type_annotation = source.type_annotation.clone_in_with_semantic_ids(allocator);
        param.optional = source.optional;
        param.accessibility = source.accessibility;
        param.readonly = source.readonly;
        param.r#override = source.r#override;
    }
    if let (Some(rest), Some(source_rest)) = (&mut new_params.rest, &source_params.rest) {
        rest.decorators = source_rest.decorators.clone_in_with_semantic_ids(allocator);
        rest.type_annotation = source_rest.type_annotation.clone_in_with_semantic_ids(allocator);
    }
}

/// Build an oxc `Function` from a compiled codegen function. `r#type` selects
/// declaration vs expression. Mirrors the Babel `ReplaceFnVisitor` field copy.
fn ox_build_function<'a>(
    ast: &AstBuilder<'a>,
    codegen: CodegenFunction<'a>,
    fn_type: FunctionType,
) -> ArenaBox<'a, Function<'a>> {
    Function::boxed(
        codegen.span.unwrap_or_default(),
        fn_type,
        codegen.id,
        codegen.generator,
        codegen.is_async,
        false,
        None,
        None,
        codegen.params,
        None,
        Some(codegen.body),
        ast,
    )
}

/// Build the compiled replacement as an `Expression`, matching the original node
/// kind (arrow vs function expression). Mirrors `build_compiled_expression_matching_kind`.
fn ox_build_compiled_expression<'a>(
    ast: &AstBuilder<'a>,
    codegen: CodegenFunction<'a>,
    original_kind: OriginalFnKind,
) -> Expression<'a> {
    match original_kind {
        OriginalFnKind::ArrowFunctionExpression => Expression::new_arrow_function_expression(
            codegen.span.unwrap_or_default(),
            codegen.is_async,
            None,
            codegen.params,
            None,
            ArrowFunctionBody::FunctionBody(codegen.body),
            ast,
        ),
        _ => Expression::FunctionExpression(ox_build_function(
            ast,
            codegen,
            FunctionType::FunctionExpression,
        )),
    }
}

/// Substitute a compiled codegen function into the original `Function` node in
/// place. Mirrors the Babel `ReplaceFnVisitor` replacement of a function
/// declaration or expression.
fn ox_replace_function<'a>(
    ast: &AstBuilder<'a>,
    func: &mut Function<'a>,
    codegen: CodegenFunction<'a>,
) {
    // When the compiled function does not initialize a memo cache, the body is
    // left essentially intact, so the original TS signature (type parameters,
    // `this` parameter, return type, and per-parameter type annotations) is
    // preserved. Functions that memoize drop these types, mirroring Babel.
    let keep_types = codegen.memo_slots_used == 0;
    let mut params = codegen.params;
    if keep_types {
        copy_param_ts_metadata(ast.allocator(), &mut params, &func.params);
    } else {
        func.type_parameters = None;
        func.return_type = None;
        func.this_param = None;
    }
    let source_id_span = func.id.as_ref().map(|id| id.span);
    func.id = codegen.id;
    if let (Some(id), Some(span)) = (&mut func.id, source_id_span) {
        id.span = span;
    }
    func.params = params;
    func.body = Some(codegen.body);
    func.generator = codegen.generator;
    func.r#async = codegen.is_async;
    func.declare = false;
}

/// Substitute a compiled codegen function into the original
/// `ArrowFunctionExpression` node in place. Mirrors the Babel
/// `ReplaceFnVisitor` replacement of an arrow function.
fn ox_replace_arrow<'a>(
    ast: &AstBuilder<'a>,
    arrow: &mut ArrowFunctionExpression<'a>,
    codegen: CodegenFunction<'a>,
) {
    let keep_types = codegen.memo_slots_used == 0;
    let mut params = codegen.params;
    if keep_types {
        copy_param_ts_metadata(ast.allocator(), &mut params, &arrow.params);
    } else {
        arrow.type_parameters = None;
        arrow.return_type = None;
    }
    arrow.params = params;
    arrow.body = ArrowFunctionBody::FunctionBody(codegen.body);
    arrow.r#async = codegen.is_async;
}

/// Build `const <name> = <gating_expression>;`
fn ox_build_gated_const_decl<'a>(
    ast: &AstBuilder<'a>,
    gating_expression: &Expression<'a>,
    name: &str,
    name_span: Span,
    declaration_span: Span,
) -> Statement<'a> {
    let declarator = VariableDeclarator::new(
        declaration_span,
        BindingPattern::new_binding_identifier(name_span, ox_atom(ast, name), ast),
        None,
        Some(gating_expression.clone_in_with_semantic_ids(ast.allocator())),
        false,
        ast,
    );
    Statement::new_variable_declaration(
        declaration_span,
        VariableDeclarationKind::Const,
        [declarator],
        false,
        ast,
    )
}

/// Target-span filter for pruning [`OxcVisitor`] traversals so statements and
/// subtrees that contain no compiled function are skipped in amortized `O(1)`.
enum SpanFilter {
    /// Cannot prune (e.g., synthetic AST where a target has an empty span).
    All,
    /// Single non-empty target span.
    Single(Span),
    /// Sorted, strictly disjoint non-empty target spans with a monotonic DFS hint.
    Sorted { targets: Vec<Span>, hint: usize },
}

impl SpanFilter {
    fn from_spans(mut spans: Vec<Span>) -> Self {
        if spans.is_empty() || spans.iter().any(|s| s.is_empty()) {
            return Self::All;
        }
        if spans.len() == 1 {
            return Self::Single(spans[0]);
        }
        spans.sort_unstable_by_key(|s| (s.start, s.end));
        let mut merged: Vec<Span> = Vec::with_capacity(spans.len());
        for span in spans {
            if let Some(last) = merged.last_mut()
                && span.start <= last.end
            {
                if span.end > last.end {
                    last.end = span.end;
                }
            } else {
                merged.push(span);
            }
        }
        if merged.len() == 1 {
            Self::Single(merged[0])
        } else {
            Self::Sorted { targets: merged, hint: 0 }
        }
    }

    #[inline]
    fn from_single(span: Span) -> Self {
        if span.is_empty() { Self::All } else { Self::Single(span) }
    }

    #[inline]
    fn overlaps(&mut self, container: Span) -> bool {
        if container.is_empty() {
            return true;
        }
        match self {
            Self::All => true,
            Self::Single(target) => target.start < container.end && container.start < target.end,
            Self::Sorted { targets, hint } => {
                if container.end <= targets[0].start
                    || container.start >= targets[targets.len() - 1].end
                {
                    return false;
                }
                if *hint > 0 && targets[*hint - 1].end > container.start {
                    *hint = targets.partition_point(|t| t.end <= container.start);
                } else {
                    while *hint < targets.len() && targets[*hint].end <= container.start {
                        *hint += 1;
                    }
                }
                *hint < targets.len() && targets[*hint].start < container.end
            }
        }
    }
}

/// The one visitor type behind every oxc-AST traversal of the transform phase,
/// selected by [`OxcVisitMode`].
///
/// Every distinct `Visit`/`VisitMut` implementor monomorphizes the entire
/// generated AST walk, so the traversals here (batched function replacement +
/// sibling outlined-decl insertion, gated replacement, original-function lookup,
/// hoisted-gating prefix insertion) share this single type — and thereby a
/// single copy of the walk in the binary. Each overridden method must behave
/// exactly like the default walk in the modes that do not use it.
struct OxcVisitor<'a, 'b> {
    ast: &'b AstBuilder<'a>,
    span_filter: SpanFilter,
    mode: OxcVisitMode<'a, 'b>,
}

/// Which traversal an [`OxcVisitor`] performs.
enum OxcVisitMode<'a, 'b> {
    /// Replace every non-gated compiled function and insert all sibling outlined
    /// function declarations in a single span-pruned traversal, each matched by
    /// its original function's scope. Mirrors Babel `ReplaceFnVisitor` +
    /// `originalFn.insertAfter(...)`.
    ReplaceFns {
        /// Compiled replacement for each original function, keyed by the function's
        /// `scope_id` cell. Codegen-built nodes carry no cells, so they are never
        /// matched.
        replacements: FxHashMap<ScopeId, CodegenFunction<'a>>,
        /// Outlined function declarations to insert immediately after the
        /// statement declaring each `FunctionDeclaration` original, paired with
        /// original replacement order for deterministic annex-B fallback.
        outlined_after: FxHashMap<ScopeId, (usize, Vec<Statement<'a>>)>,
    },
    /// Replace one function (matched by its scope) with a gated conditional
    /// expression. Mirrors the Babel `ReplaceWithGatedVisitor`.
    ReplaceWithGated {
        scope_id: ScopeId,
        gating_expression: &'b Expression<'a>,
        /// Pending `export default Name;` to insert after a named export-default fn.
        export_default_name: Option<Ident<'a>>,
        done: bool,
    },
    /// Find the function with scope `scope_id` and clone it as an expression
    /// (a declaration becomes a `FunctionExpression`), for
    /// [`ox_clone_original_fn_as_expression`]. Mutates nothing.
    FindOriginalFn { scope_id: ScopeId, found: Option<Expression<'a>> },
    /// Insert hoisted-gating helper declarations immediately before the
    /// statement declaring the function with scope `scope_id`, in whatever
    /// statement list that statement lives.
    InsertBefore {
        scope_id: ScopeId,
        /// Declarations to insert; drained on insertion.
        decls: Vec<Statement<'a>>,
    },
}

type GatedStatementMatch<'a> = (Option<(Ident<'a>, Span)>, Option<Span>);

impl<'a> OxcVisitor<'a, '_> {
    #[inline]
    fn is_done(&self) -> bool {
        match &self.mode {
            OxcVisitMode::ReplaceFns { replacements, outlined_after } => {
                replacements.is_empty() && outlined_after.is_empty()
            }
            OxcVisitMode::ReplaceWithGated { done, .. } => *done,
            OxcVisitMode::FindOriginalFn { found, .. } => found.is_some(),
            OxcVisitMode::InsertBefore { decls, .. } => decls.is_empty(),
        }
    }

    /// In [`OxcVisitMode::ReplaceWithGated`]: if `stmt` is the target function
    /// declaration (bare, `export`-wrapped, or `export default`), substitute
    /// the gated replacement, mark the mode done, and return `true`.
    fn try_replace_gated_statement(&mut self, stmt: &mut Statement<'a>) -> bool {
        let ast = self.ast;
        let OxcVisitMode::ReplaceWithGated {
            scope_id,
            gating_expression,
            export_default_name,
            done,
        } = &mut self.mode
        else {
            return false;
        };
        let scope_id = *scope_id;
        let gating_expression = *gating_expression;
        // FunctionDeclaration → `const Foo = gating() ? ... : ...;`
        let replacement: Option<GatedStatementMatch<'a>> = match &*stmt {
            Statement::FunctionDeclaration(f) if f.scope_id.get() == Some(scope_id) => {
                Some((f.id.as_ref().map(|id| (id.name, id.span)), None))
            }
            Statement::ExportDeclaration(e) => match &e.declaration {
                Declaration::FunctionDeclaration(f) if f.scope_id.get() == Some(scope_id) => {
                    Some((f.id.as_ref().map(|id| (id.name, id.span)), Some(e.span)))
                }
                _ => None,
            },
            _ => None,
        };
        let gated = if let Some((name, export_span)) = replacement {
            let (name, name_span) =
                name.map_or(("anonymous", SPAN), |(name, span)| (name.as_str(), span));
            let const_decl =
                ox_build_gated_const_decl(ast, gating_expression, name, name_span, SPAN);
            if let Some(export_span) = export_span {
                let decl = match const_decl {
                    Statement::VariableDeclaration(d) => Declaration::VariableDeclaration(d),
                    _ => unreachable!(),
                };
                Statement::new_export_declaration(export_span, decl, ast)
            } else {
                const_decl
            }
        } else if let Statement::ExportDefaultDeclaration(e) = &*stmt
            && let ExportDefaultDeclarationKind::FunctionDeclaration(f) = &e.declaration
            && f.scope_id.get() == Some(scope_id)
        {
            let export_span = e.span;
            let id = f.id.as_ref().map(|id| (id.name, id.span));
            if let Some((name, name_span)) = id {
                *export_default_name = Some(name);
                ox_build_gated_const_decl(
                    ast,
                    gating_expression,
                    name.as_str(),
                    name_span,
                    export_span,
                )
            } else {
                Statement::new_export_default_declaration(
                    export_span,
                    ExportDefaultDeclarationKind::from(
                        gating_expression.clone_in_with_semantic_ids(ast.allocator()),
                    ),
                    ast,
                )
            }
        } else {
            return false;
        };
        gated.set_node_id(stmt.node_id());
        *stmt = gated;
        *done = true;
        true
    }
}

impl<'a> oxc_ast_visit::VisitMut<'a> for OxcVisitor<'a, '_> {
    fn visit_statement(&mut self, stmt: &mut Statement<'a>) {
        if self.is_done() || !self.span_filter.overlaps(stmt.span()) {
            return;
        }
        oxc_ast_visit::walk_mut::walk_statement(self, stmt);
    }

    fn visit_variable_declarator(&mut self, decl: &mut VariableDeclarator<'a>) {
        if self.is_done() || !self.span_filter.overlaps(decl.span) {
            return;
        }
        oxc_ast_visit::walk_mut::walk_variable_declarator(self, decl);
    }

    fn visit_class(&mut self, class: &mut Class<'a>) {
        if self.is_done() || !self.span_filter.overlaps(class.span) {
            return;
        }
        oxc_ast_visit::walk_mut::walk_class(self, class);
    }

    fn visit_ts_type(&mut self, _ty: &mut TSType<'a>) {
        // Compiled JavaScript functions never appear inside TypeScript type annotations.
    }

    fn visit_function(&mut self, func: &mut Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        if self.is_done() || !self.span_filter.overlaps(func.span) {
            return;
        }
        let ast = self.ast;
        match &mut self.mode {
            OxcVisitMode::ReplaceFns { replacements, .. } => {
                if let Some(scope_id) = func.scope_id.get()
                    && let Some(codegen) = replacements.remove(&scope_id)
                {
                    ox_replace_function(ast, func, codegen);
                    return;
                }
            }
            OxcVisitMode::ReplaceWithGated { .. } | OxcVisitMode::InsertBefore { .. } => {}
            OxcVisitMode::FindOriginalFn { scope_id, found } => {
                if func.scope_id.get() == Some(*scope_id) {
                    let f = Function::boxed(
                        func.span,
                        FunctionType::FunctionExpression,
                        func.id.clone_in_with_semantic_ids(ast.allocator()),
                        func.generator,
                        func.r#async,
                        false,
                        None,
                        None,
                        func.params.clone_in_with_semantic_ids(ast.allocator()),
                        None,
                        func.body.clone_in_with_semantic_ids(ast.allocator()),
                        ast,
                    );
                    *found = Some(Expression::FunctionExpression(f));
                    return;
                }
            }
        }
        oxc_ast_visit::walk_mut::walk_function(self, func, flags);
    }

    fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
        if self.is_done() || !self.span_filter.overlaps(arrow.span) {
            return;
        }
        let ast = self.ast;
        match &mut self.mode {
            OxcVisitMode::ReplaceFns { replacements, .. } => {
                if let Some(scope_id) = arrow.scope_id.get()
                    && let Some(codegen) = replacements.remove(&scope_id)
                {
                    ox_replace_arrow(ast, arrow, codegen);
                    return;
                }
            }
            OxcVisitMode::ReplaceWithGated { .. } | OxcVisitMode::InsertBefore { .. } => {}
            OxcVisitMode::FindOriginalFn { scope_id, found } => {
                if arrow.scope_id.get() == Some(*scope_id) {
                    *found = Some(Expression::ArrowFunctionExpression(ArenaBox::new_in(
                        arrow.clone_in_with_semantic_ids(ast.allocator()),
                        ast,
                    )));
                    return;
                }
            }
        }
        oxc_ast_visit::walk_mut::walk_arrow_function_expression(self, arrow);
    }

    fn visit_statements(&mut self, stmts: &mut ArenaVec<'a, Statement<'a>>) {
        if self.is_done() {
            return;
        }
        match &mut self.mode {
            OxcVisitMode::ReplaceFns { outlined_after, .. } if outlined_after.is_empty() => {
                for stmt in stmts.iter_mut() {
                    if self.is_done() {
                        break;
                    }
                    if !self.span_filter.overlaps(stmt.span()) {
                        continue;
                    }
                    oxc_ast_visit::walk_mut::walk_statement(self, stmt);
                }
                return;
            }
            OxcVisitMode::ReplaceFns { .. } => {
                let mut i = 0;
                while i < stmts.len() {
                    if self.is_done() {
                        break;
                    }
                    if !self.span_filter.overlaps(stmts[i].span()) {
                        i += 1;
                        continue;
                    }
                    let (pending_outlined, should_walk) =
                        if let OxcVisitMode::ReplaceFns { replacements, outlined_after } =
                            &mut self.mode
                        {
                            if let Some(decl_scope_id) = ox_declared_fn_scope_id(&stmts[i])
                                && let Some((_, decls)) = outlined_after.remove(&decl_scope_id)
                            {
                                // A compiled FunctionDeclaration contains no nested compiled targets,
                                // so only walk it when it also needs in-place replacement.
                                let needs_replace = replacements.contains_key(&decl_scope_id);
                                (Some(decls), needs_replace)
                            } else {
                                (None, true)
                            }
                        } else {
                            (None, true)
                        };
                    if should_walk {
                        oxc_ast_visit::walk_mut::walk_statement(self, &mut stmts[i]);
                    }
                    if let Some(decls) = pending_outlined {
                        // Babel inserts each outlined function via `originalFn.insertAfter(...)`,
                        // anchored at the same original node, so repeated insertions reverse the
                        // emitted order. Splicing in reverse reproduces that in one shift.
                        let count = decls.len();
                        stmts.splice(i + 1..i + 1, decls.into_iter().rev());
                        i += 1 + count;
                    } else {
                        i += 1;
                    }
                }
                return;
            }
            OxcVisitMode::InsertBefore { .. } => {
                let mut i = 0;
                while i < stmts.len() {
                    if self.is_done() {
                        break;
                    }
                    if !self.span_filter.overlaps(stmts[i].span()) {
                        i += 1;
                        continue;
                    }
                    if let OxcVisitMode::InsertBefore { scope_id, decls } = &mut self.mode
                        && ox_declares_fn_with_scope(&stmts[i], *scope_id)
                    {
                        stmts.splice(i..i, std::mem::take(decls));
                        return;
                    }
                    oxc_ast_visit::walk_mut::walk_statement(self, &mut stmts[i]);
                    i += 1;
                }
                return;
            }
            OxcVisitMode::FindOriginalFn { .. } => {
                for stmt in stmts.iter_mut() {
                    if self.is_done() {
                        break;
                    }
                    if !self.span_filter.overlaps(stmt.span()) {
                        continue;
                    }
                    oxc_ast_visit::walk_mut::walk_statement(self, stmt);
                }
                return;
            }
            OxcVisitMode::ReplaceWithGated { .. } => {}
        }

        let mut i = 0;
        while i < stmts.len() {
            if self.is_done() {
                break;
            }
            if !self.span_filter.overlaps(stmts[i].span()) {
                i += 1;
                continue;
            }
            if self.try_replace_gated_statement(&mut stmts[i]) {
                break;
            }
            oxc_ast_visit::walk_mut::walk_statement(self, &mut stmts[i]);
            i += 1;
        }

        // Insert `export default Name;` right after the replaced declaration.
        if let OxcVisitMode::ReplaceWithGated { export_default_name, .. } = &mut self.mode
            && let Some(name) = export_default_name.take()
        {
            let ident = Expression::new_identifier(SPAN, name, self.ast);
            let export = Statement::new_export_default_declaration(
                SPAN,
                ExportDefaultDeclarationKind::from(ident),
                self.ast,
            );
            // Find the const decl we just inserted (it has name `name`); insert after.
            let pos = stmts.iter().position(|s| {
                matches!(s, Statement::VariableDeclaration(d)
                    if d.declarations.first().is_some_and(|decl| matches!(&decl.id,
                        BindingPattern::BindingIdentifier(b) if b.name == name)))
            });
            if let Some(pos) = pos {
                stmts.insert(pos + 1, export);
            } else {
                stmts.push(export);
            }
        }
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if self.is_done() || !self.span_filter.overlaps(expr.span()) {
            return;
        }
        if let OxcVisitMode::ReplaceWithGated { scope_id, gating_expression, done, .. } =
            &mut self.mode
        {
            let matched = match expr {
                Expression::FunctionExpression(f) => f.scope_id.get() == Some(*scope_id),
                Expression::ArrowFunctionExpression(f) => f.scope_id.get() == Some(*scope_id),
                _ => false,
            };
            if matched {
                *expr = gating_expression.clone_in_with_semantic_ids(self.ast.allocator());
                *done = true;
                return;
            }
        }
        oxc_ast_visit::walk_mut::walk_expression(self, expr);
    }
}

/// Allocate a `&'a str` in the arena (satisfies the builders' `Into<Ident>` /
/// `IntoIn` slots).
fn ox_atom<'a>(ast: &AstBuilder<'a>, s: &str) -> &'a str {
    oxc_allocator::StringBuilder::from_str_in(s, ast.allocator()).into_str()
}

/// Build `<callee_name>()` as an oxc call expression.
fn ox_gating_call<'a>(ast: &AstBuilder<'a>, callee_name: &str) -> Expression<'a> {
    Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(SPAN, ox_atom(ast, callee_name), ast),
        None,
        [],
        false,
        ast,
    )
}

/// Apply the conditional gating pattern to the oxc program. Mirrors
/// `apply_gated_function_conditional`.
fn ox_apply_gated_conditional<'a>(
    ast: &AstBuilder<'a>,
    program: &mut Program<'a>,
    replacement: OxcReplacement<'a>,
    context: &mut ProgramContext<'a>,
) {
    let OxcReplacement {
        fn_scope_id: scope_id,
        fn_span,
        original_kind,
        codegen_fn,
        gating,
        referenced_before_declaration,
    } = replacement;
    let gating_config = gating.unwrap();
    let gating_import = context.add_import_specifier(
        &gating_config.source,
        &gating_config.import_specifier_name,
        None,
    );

    // Clone the original function (matched by its scope) as the fallback
    // expression BEFORE replacing it.
    let original_expr = ox_clone_original_fn_as_expression(ast, program, scope_id, fn_span);
    let original_expr = match original_expr {
        Some(e) => e,
        None => return,
    };

    let compiled_expr = ox_build_compiled_expression(ast, codegen_fn, original_kind);

    if referenced_before_declaration {
        ox_apply_hoisted_gating(
            ast,
            program,
            scope_id,
            fn_span,
            original_expr,
            compiled_expr,
            &gating_import.name,
            context,
        );
        return;
    }

    // gating() ? compiled : original
    let gating_expression = Expression::new_conditional_expression(
        SPAN,
        ox_gating_call(ast, &gating_import.name),
        compiled_expr,
        original_expr,
        ast,
    );

    let mut visitor = OxcVisitor {
        ast,
        span_filter: SpanFilter::from_single(fn_span),
        mode: OxcVisitMode::ReplaceWithGated {
            scope_id,
            gating_expression: &gating_expression,
            export_default_name: None,
            done: false,
        },
    };
    oxc_ast_visit::VisitMut::visit_program(&mut visitor, program);
}

/// Preserve a hoisted declaration when gating a function referenced earlier.
/// Mirrors upstream `insertAdditionalFunctionDeclaration` in Gating.ts.
#[expect(clippy::too_many_arguments)]
fn ox_apply_hoisted_gating<'a>(
    ast: &AstBuilder<'a>,
    program: &mut Program<'a>,
    scope_id: ScopeId,
    fn_span: Span,
    original: Expression<'a>,
    compiled: Expression<'a>,
    gate: &str,
    context: &mut ProgramContext<'a>,
) {
    let (
        Expression::FunctionExpression(mut original),
        Expression::FunctionExpression(mut compiled),
    ) = (original, compiled)
    else {
        unreachable!()
    };
    let id = original.id.as_ref().unwrap().clone_in(ast.allocator());
    let condition = context.new_uid(&format!("{gate}_result"));
    let unoptimized = context.new_uid(&format!("{}_unoptimized", id.name));
    let optimized = context.new_uid(&format!("{}_optimized", id.name));
    original.id.as_mut().unwrap().name = unoptimized;
    compiled.id.as_mut().unwrap().name = optimized;
    original.r#type = FunctionType::FunctionDeclaration;
    compiled.r#type = FunctionType::FunctionDeclaration;

    let mut params = original.params.clone_in(ast.allocator());
    for (index, parameter) in params.items.iter_mut().enumerate() {
        parameter.pattern =
            BindingPattern::new_binding_identifier(SPAN, ox_atom(ast, &format!("arg{index}")), ast);
        parameter.initializer = None;
        parameter.type_annotation = None;
    }
    let rest_index = params.items.len();
    if let Some(rest) = &mut params.rest {
        rest.rest.argument = BindingPattern::new_binding_identifier(
            SPAN,
            ox_atom(ast, &format!("arg{rest_index}")),
            ast,
        );
        rest.type_annotation = None;
    }
    let call = |callee: Ident<'a>| {
        let mut args = ArenaVec::new_in(ast);
        for parameter in &params.items {
            let BindingPattern::BindingIdentifier(binding) = &parameter.pattern else {
                unreachable!()
            };
            args.push(Argument::from(Expression::new_identifier(SPAN, binding.name, ast)));
        }
        if let Some(rest) = &params.rest {
            let BindingPattern::BindingIdentifier(binding) = &rest.rest.argument else {
                unreachable!()
            };
            args.push(Argument::new_spread_element(
                SPAN,
                Expression::new_identifier(SPAN, binding.name, ast),
                ast,
            ));
        }
        Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(SPAN, callee, ast),
            None,
            args,
            false,
            ast,
        )
    };
    let body = FunctionBody::boxed(
        SPAN,
        [],
        [
            Statement::new_if_statement(
                SPAN,
                Expression::new_identifier(SPAN, condition, ast),
                Statement::new_return_statement(SPAN, Some(call(optimized)), ast),
                None,
                ast,
            ),
            Statement::new_return_statement(SPAN, Some(call(unoptimized)), ast),
        ],
        ast,
    );
    let wrapper = CodegenFunction {
        span: Some(original.span),
        id: Some(id),
        params,
        body,
        generator: false,
        is_async: false,
        memo_slots_used: 1,
        outlined: Vec::new(),
    };
    let replacements = FxHashMap::from_iter([(scope_id, wrapper)]);
    let mut visitor = OxcVisitor {
        ast,
        span_filter: SpanFilter::from_single(fn_span),
        mode: OxcVisitMode::ReplaceFns { replacements, outlined_after: FxHashMap::default() },
    };
    oxc_ast_visit::VisitMut::visit_program(&mut visitor, program);
    let decls = vec![
        Statement::FunctionDeclaration(compiled),
        ox_build_gated_const_decl(ast, &ox_gating_call(ast, gate), condition.as_str(), SPAN, SPAN),
        Statement::FunctionDeclaration(original),
    ];
    let mut visitor = OxcVisitor {
        ast,
        span_filter: SpanFilter::from_single(fn_span),
        mode: OxcVisitMode::InsertBefore { scope_id, decls },
    };
    oxc_ast_visit::VisitMut::visit_program(&mut visitor, program);
}

/// Clone the original function with scope `scope_id` as an `Expression`
/// (FunctionDeclaration becomes a FunctionExpression). Mirrors
/// `clone_original_fn_as_expression`.
///
/// Takes `&mut Program` only because the walk is shared with the mutating
/// [`OxcVisitor`] modes; [`OxcVisitMode::FindOriginalFn`] mutates nothing.
fn ox_clone_original_fn_as_expression<'a>(
    ast: &AstBuilder<'a>,
    program: &mut Program<'a>,
    scope_id: ScopeId,
    fn_span: Span,
) -> Option<Expression<'a>> {
    let mut finder = OxcVisitor {
        ast,
        span_filter: SpanFilter::from_single(fn_span),
        mode: OxcVisitMode::FindOriginalFn { scope_id, found: None },
    };
    oxc_ast_visit::VisitMut::visit_program(&mut finder, program);
    let OxcVisitMode::FindOriginalFn { found, .. } = finder.mode else { unreachable!() };
    found
}

/// Substitute every compiled oxc function into the program in place and add the
/// required imports.
///
/// The replacement walks match original functions by their `scope_id` cells
/// (populated by the caller's semantic build); codegen-built nodes carry no
/// cells, so they can never be spuriously matched.
fn ox_transform_program<'a>(
    ast: &AstBuilder<'a>,
    program: &mut Program<'a>,
    replacements: Vec<OxcReplacement<'a>>,
    context: &mut ProgramContext<'a>,
) {
    // Anchor generated top-level imports immediately before the first source
    // statement. Keep the span empty so the imports remain unmapped. The
    // preceding offset also keeps them distinct from comments attached to the
    // first statement, while avoiding `SPAN` (`0..0`), which makes later
    // transforms mistake them for source text at the beginning of the file.
    let import_span = program
        .body
        .first()
        .map_or(SPAN, |statement| Span::empty(statement.span().start.saturating_sub(1)));

    // Outlined function declarations are placed differently depending on the
    // original function's syntactic kind, mirroring `insertNewOutlinedFunctionNode`
    // in TS `Program.ts`:
    //   - FunctionDeclaration originals: inserted as a sibling immediately after the
    //     original function (Babel `insertAfter`), however deeply nested it is.
    //   - (Arrow)FunctionExpression originals: appended at the end of the program
    //     body (Babel `pushContainer('body', ...)`), since inserting as a sibling
    //     would corrupt the parent expression. Candidates whose HIR references
    //     an outer lexical binding are kept inline for these roots, so this
    //     placement cannot hoist them past the binding they reference.
    let mut appended_outlined_decls: Vec<Statement<'a>> = Vec::new();
    let needs_memo_import = replacements.iter().any(|r| codegen_uses_memo_cache(&r.codegen_fn));

    let mut replace_map: FxHashMap<ScopeId, CodegenFunction<'a>> =
        FxHashMap::with_capacity_and_hasher(replacements.len(), Default::default());
    let mut outlined_after: FxHashMap<ScopeId, (usize, Vec<Statement<'a>>)> = FxHashMap::default();
    let mut target_spans: Vec<Span> = Vec::with_capacity(replacements.len());
    let mut gated_replacements = Vec::new();

    for (order, mut replacement) in replacements.into_iter().enumerate() {
        let scope_id = replacement.fn_scope_id;
        let fn_span = replacement.fn_span;
        let original_kind = replacement.original_kind;
        let mut sibling_outlined_decls: Vec<Statement<'a>> = Vec::new();
        let insert_as_sibling = original_kind == OriginalFnKind::FunctionDeclaration;
        for outlined in std::mem::take(&mut replacement.codegen_fn.outlined) {
            let func = ox_build_function(ast, outlined.func, FunctionType::FunctionDeclaration);
            let stmt = Statement::FunctionDeclaration(func);
            if insert_as_sibling {
                sibling_outlined_decls.push(stmt);
            } else {
                appended_outlined_decls.push(stmt);
            }
        }

        let has_sibling_outlined = !sibling_outlined_decls.is_empty();
        if has_sibling_outlined {
            outlined_after.insert(scope_id, (order, sibling_outlined_decls));
        }

        if replacement.gating.is_some() {
            if has_sibling_outlined {
                // Ensure the single ReplaceFns pass visits this FunctionDeclaration to
                // insert its sibling outlined declarations while its scope id is intact.
                target_spans.push(fn_span);
            }
            gated_replacements.push(replacement);
        } else {
            target_spans.push(fn_span);
            replace_map.insert(scope_id, replacement.codegen_fn);
        }
    }

    // Substitute every non-gated compiled function and insert all sibling outlined
    // declarations in a single span-pruned program walk. Gated functions are
    // replaced by a conditional in the loop below, not edited in place.
    if !replace_map.is_empty() || !outlined_after.is_empty() {
        let mode = OxcVisitMode::ReplaceFns { replacements: replace_map, outlined_after };
        let mut visitor =
            OxcVisitor { ast, span_filter: SpanFilter::from_spans(target_spans), mode };
        oxc_ast_visit::VisitMut::visit_program(&mut visitor, program);
        // Any remaining `outlined_after` entries came from sloppy-mode annex-B
        // positions (`if (c) function F() {}`) that do not sit directly in a
        // statement list; degrade to appending at top level in original order.
        let OxcVisitMode::ReplaceFns { outlined_after, .. } = visitor.mode else { unreachable!() };
        if !outlined_after.is_empty() {
            let mut leftovers: Vec<(usize, Vec<Statement<'a>>)> =
                outlined_after.into_values().collect();
            leftovers.sort_unstable_by_key(|(order, _)| *order);
            for (_, decls) in leftovers {
                program.body.extend(decls);
            }
        }
    }

    for replacement in gated_replacements {
        ox_apply_gated_conditional(ast, program, replacement, context);
    }

    // Append outlined function declarations (from expression-parented originals) at
    // the top level.
    program.body.extend(appended_outlined_decls);

    // Register the memo cache import; codegen emitted its pre-reserved local name.
    if needs_memo_import {
        context.add_memo_cache_import();
    }

    ox_add_imports_to_program(ast, program, context, import_span);
}

fn codegen_uses_memo_cache(codegen_fn: &CodegenFunction<'_>) -> bool {
    codegen_fn.memo_slots_used > 0
        || codegen_fn.outlined.iter().any(|outlined| codegen_uses_memo_cache(&outlined.func))
}

/// If `stmt` declares a `FunctionDeclaration` (bare, `export`-wrapped, or
/// `export default`), return its semantic `ScopeId`.
#[inline]
fn ox_declared_fn_scope_id(stmt: &Statement<'_>) -> Option<ScopeId> {
    match stmt {
        Statement::FunctionDeclaration(f) => f.scope_id.get(),
        Statement::ExportDeclaration(e) => match &e.declaration {
            Declaration::FunctionDeclaration(f) => f.scope_id.get(),
            _ => None,
        },
        Statement::ExportDefaultDeclaration(e) => match &e.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(f) => f.scope_id.get(),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `stmt` declares the function with scope `scope_id` — a bare
/// `FunctionDeclaration` or one wrapped in an `export` / `export default`.
#[inline]
fn ox_declares_fn_with_scope(stmt: &Statement<'_>, scope_id: ScopeId) -> bool {
    ox_declared_fn_scope_id(stmt) == Some(scope_id)
}

/// Insert import declarations into the oxc program. Mirrors `add_imports_to_program`
/// in imports.rs but builds oxc nodes. Handles ESM imports, CommonJS require, and
/// merging into an existing non-namespaced import of the same module.
fn ox_add_imports_to_program<'a>(
    ast: &AstBuilder<'a>,
    program: &mut Program<'a>,
    context: &ProgramContext,
    import_span: Span,
) {
    if !context.has_pending_imports() {
        return;
    }
    let imports = context.imports();

    // Existing non-namespaced value imports matching pending modules.
    let mut existing_import_indices: FxHashMap<&str, usize> = FxHashMap::default();
    for (idx, stmt) in program.body.iter().enumerate() {
        if let Statement::ImportDeclaration(import) = stmt
            && ox_is_non_namespaced_import(import)
            && let Some(source) = import.source.value.as_str()
            && imports.contains_key(source)
        {
            existing_import_indices.entry(source).or_insert(idx);
        }
    }

    let mut sorted_modules: Vec<_> = imports.iter().collect();
    sorted_modules.sort_unstable_by_key(|(a, _)| a.cow_to_lowercase());

    let is_module = matches!(program.source_type.module_kind(), oxc_span::ModuleKind::Module);

    let mut new_stmts: Vec<Statement<'a>> = Vec::new();

    for (module_name, imports_map) in sorted_modules {
        let mut sorted_imports: Vec<_> = imports_map.values().collect();
        sorted_imports.sort_unstable_by(|a, b| a.imported.as_str().cmp(b.imported.as_str()));

        if let Some(&idx) = existing_import_indices.get(module_name.as_str()) {
            // Merge into the existing import declaration.
            if let Statement::ImportDeclaration(import) = &mut program.body[idx] {
                let specifier_span = Span::empty(import.span.start);
                let specifiers = import.specifiers.get_or_insert_with(|| ArenaVec::new_in(ast));
                for spec in &sorted_imports {
                    specifiers.push(ox_make_import_specifier(ast, spec, specifier_span));
                }
            }
        } else if is_module {
            // ESM: import { imported as local, ... } from 'module'
            let mut specifiers = ArenaVec::new_in(ast);
            for spec in &sorted_imports {
                specifiers.push(ox_make_import_specifier(ast, spec, import_span));
            }
            let source = StringLiteral::new(import_span, ox_atom(ast, module_name), None, ast);
            let import = ImportDeclaration::boxed(
                import_span,
                Some(specifiers),
                source,
                None,
                None,
                ImportOrExportKind::Value,
                ast,
            );
            new_stmts.push(Statement::ImportDeclaration(import));
        } else {
            // CommonJS: const { imported: local, ... } = require('module')
            let mut props = ArenaVec::new_in(ast);
            for spec in &sorted_imports {
                let key = PropertyKey::new_static_identifier(
                    import_span,
                    ox_atom(ast, &spec.imported),
                    ast,
                );
                let value = BindingPattern::new_binding_identifier(
                    import_span,
                    ox_atom(ast, &spec.name),
                    ast,
                );
                props.push(BindingProperty::new(import_span, key, value, false, ast));
            }
            let object_pattern = BindingPattern::new_object_pattern(import_span, props, None, ast);
            let require_call = Expression::new_call_expression(
                import_span,
                Expression::new_identifier(import_span, "require", ast),
                None,
                [Argument::new_string_literal(import_span, ox_atom(ast, module_name), None, ast)],
                false,
                ast,
            );
            let declarator = VariableDeclarator::new(
                import_span,
                object_pattern,
                None,
                Some(require_call),
                false,
                ast,
            );
            let decl = VariableDeclaration::boxed(
                import_span,
                VariableDeclarationKind::Const,
                [declarator],
                false,
                ast,
            );
            new_stmts.push(Statement::VariableDeclaration(decl));
        }
    }

    if !new_stmts.is_empty() {
        let cap = new_stmts.len() + program.body.len();
        let old_body = std::mem::replace(&mut program.body, ArenaVec::with_capacity_in(cap, ast));
        program.body.extend(new_stmts);
        program.body.extend(old_body);
    }
}

/// Build an oxc named import specifier `imported as local`. Mirrors `make_import_specifier`.
fn ox_make_import_specifier<'a>(
    ast: &AstBuilder<'a>,
    spec: &super::imports::NonLocalImportSpecifier,
    span: Span,
) -> ImportDeclarationSpecifier<'a> {
    let imported = ModuleExportName::new_identifier_name(span, ox_atom(ast, &spec.imported), ast);
    let local = BindingIdentifier::new(span, ox_atom(ast, &spec.name), ast);
    ImportDeclarationSpecifier::new_import_specifier(
        span,
        imported,
        local,
        ImportOrExportKind::Value,
        ast,
    )
}

/// Whether an import declaration is a non-namespaced value import. Mirrors
/// `is_non_namespaced_import`.
fn ox_is_non_namespaced_import(import: &ImportDeclaration) -> bool {
    if !matches!(import.import_kind, ImportOrExportKind::Value) {
        return false;
    }
    match &import.specifiers {
        None => true,
        Some(specifiers) => {
            specifiers.iter().all(|s| matches!(s, ImportDeclarationSpecifier::ImportSpecifier(_)))
        }
    }
}

/// Main entry point for the React Compiler.
///
/// Receives the arena allocator, semantic model, the full program AST, and
/// resolved options. Returns a CompileResult carrying the compiled output to
/// apply — `None` when nothing changed — along with any diagnostics.
///
/// This function implements the logic from the TS entrypoint (Program.ts):
/// - findProgramSuppressions: find eslint/flow suppression comments
/// - findFunctionsToCompile: traverse program to find components and hooks
/// - processFn: per-function compilation with directive and suppression handling
/// - applyCompiledFunctions: replace original functions with compiled versions
pub fn compile_program<'a, const EMIT: bool>(
    allocator: &'a Allocator,
    semantic: &Semantic<'_>,
    program: &Program<'a>,
    options: PluginOptions,
    outcomes: Option<&mut Vec<FunctionCompilationOutcome>>,
) -> CompileResult<'a> {
    // Find all functions to compile in a single semantic pass. When no
    // candidates exist, return immediately with zero heap allocations and no
    // AST walk.
    let candidates = discover_candidate_scopes(semantic, program, &options);
    if candidates.is_empty() {
        return CompileResult::Success { output: None, diagnostics: Diagnostics::new() };
    }
    let queue = fetch_compile_sources(program, candidates);
    if queue.is_empty() {
        return CompileResult::Success { output: None, diagnostics: Diagnostics::new() };
    }

    thread_local! {
        static WORKSPACE: std::cell::RefCell<CompilerWorkspace> =
            std::cell::RefCell::new(CompilerWorkspace::new());
    }
    WORKSPACE.with(|cell| {
        if let Ok(mut ws) = cell.try_borrow_mut() {
            compile_program_with_queue::<EMIT>(
                allocator, semantic, program, options, queue, &mut ws, outcomes,
            )
        } else {
            let mut ws = CompilerWorkspace::new();
            compile_program_with_queue::<EMIT>(
                allocator, semantic, program, options, queue, &mut ws, outcomes,
            )
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn compile_program_with_queue<'a, const EMIT: bool>(
    allocator: &'a Allocator,
    semantic: &Semantic<'_>,
    program: &Program<'a>,
    mut options: PluginOptions,
    queue: Vec<CompileSource<'_, 'a>>,
    workspace: &mut CompilerWorkspace,
    mut outcomes: Option<&mut Vec<FunctionCompilationOutcome>>,
) -> CompileResult<'a> {
    // Compute output mode once, up front
    let output_mode = CompilerOutputMode::from_opts(&options);

    // Move `options.environment` out in O(1) so `CompiledEnvironmentTemplate`
    // builds shared registries once per file without cloning `PluginOptions` or
    // `EnvironmentConfig` per function. Template strings live in a local
    // scratch allocator so `lint()` writes 0 bytes to the caller's AST arena.
    let env_config = std::mem::take(&mut options.environment);
    let template_alloc = Allocator::default();
    let template =
        CompiledEnvironmentTemplate::for_file(env_config, &template_alloc, queue.len() >= 4);
    let active_env_config = template.config();

    // Don't check for ESLint suppressions if both validations are enabled: the
    // compiler then validates what the suppressed React rules would have.
    // Ported from upstream `main`: `compiler/crates/react_compiler/src/entrypoint/program.rs`
    // (react@03e775554a, #36173), which ports `Entrypoint/Program.ts` from
    // react@fca172e3f3 (#35184, "Ignore ESLint suppressions when ValidateMemoDeps enabled").
    let validate_exhaustive = active_env_config.validate_exhaustive_memoization_dependencies;
    let validate_hooks = active_env_config.validate_hooks_usage;
    let comments = &program.comments;
    let source_text = program.source_text;
    let flow_suppressions = options.flow_suppressions;
    let suppressions = if validate_exhaustive && validate_hooks {
        find_program_suppressions::<&str>(comments, source_text, &[], flow_suppressions)
    } else if let Some(eslint_rules) = options.eslint_suppression_rules.as_deref() {
        find_program_suppressions(comments, source_text, eslint_rules, flow_suppressions)
    } else {
        find_program_suppressions(
            comments,
            source_text,
            DEFAULT_ESLINT_SUPPRESSIONS,
            flow_suppressions,
        )
    };

    // Check for module-scope opt-out directive
    let has_module_scope_opt_out = find_directive_disabling_memoization(
        program.directives.iter().filter_map(|d| d.expression.value.as_str()),
        options.custom_opt_out_directives.as_deref(),
    )
    .is_some();

    // Create program context
    let mut context = ProgramContext::new(
        allocator,
        program.source_text,
        options,
        suppressions,
        has_module_scope_opt_out,
    );

    // The codegen back-end builds oxc nodes directly via this `AstBuilder`; `scope`
    // is a read-through view over `Semantic` for binding/reference lookups.
    let ast = AstBuilder::from_program(allocator, program);
    let scope = ScopeResolver::new(semantic);

    if EMIT {
        // Materialize file symbols up front only when custom instrumentation or
        // hook-guard imports need `add_import_specifier` before compilation;
        // normal compilation checks `ScopeResolver` lazily with zero copies.
        if active_env_config.enable_emit_instrument_forget.is_some()
            || active_env_config.enable_emit_hook_guards.is_some()
        {
            context.init_from_scope(&scope);
        }
        // Pre-register instrumentation imports to get stable local names.
        // These are needed before compilation so codegen can use the correct names.
        let (instrument_fn_name, instrument_gating_name) = if let Some(ref instrument_config) =
            active_env_config.enable_emit_instrument_forget
        {
            let fn_spec = context.add_import_specifier(
                &instrument_config.fn_.source,
                &instrument_config.fn_.import_specifier_name,
                None,
            );
            let gating_name = instrument_config.gating.as_ref().map(|g| {
                let spec = context.add_import_specifier(&g.source, &g.import_specifier_name, None);
                spec.name
            });
            (Some(fn_spec.name), gating_name)
        } else {
            (None, None)
        };

        let hook_guard_name =
            active_env_config.enable_emit_hook_guards.as_ref().map(|hook_guard_config| {
                let spec = context.add_import_specifier(
                    &hook_guard_config.source,
                    &hook_guard_config.import_specifier_name,
                    None,
                );
                spec.name
            });

        // Store pre-resolved names on context for pipeline access
        context.instrument_fn_name = instrument_fn_name;
        context.instrument_gating_name = instrument_gating_name;
        context.hook_guard_name = hook_guard_name;

        // Reserve the memo-cache import's local name (`_c`, `_c2`, ...) up front so codegen
        // can emit it directly; the import itself is registered in `ox_transform_program`,
        // and only when an applied function uses memo slots.
        context.reserve_memo_cache_name(&scope);
    }

    // Process each function and collect compiled results
    let mut compiled_fns: Vec<CompiledFunction<'_, '_, '_, '_>> = Vec::new();

    for source in &queue {
        match process_fn::<EMIT>(
            &ast,
            source,
            &scope,
            output_mode,
            &template,
            &mut context,
            workspace,
            outcomes.as_deref_mut(),
        ) {
            Ok(Some(codegen_fn)) => {
                compiled_fns.push(CompiledFunction { kind: source.kind, source, codegen_fn });
            }
            Ok(None) => {
                // Function was skipped or lint-only
            }
            Err(fatal_result) => {
                return fatal_result;
            }
        }
    }

    if !EMIT {
        return CompileResult::Success { output: None, diagnostics: context.diagnostics };
    }

    if let Err(fatal_result) = compile_outlined_functions::<EMIT>(
        &ast,
        &mut compiled_fns,
        &scope,
        program.source_type,
        output_mode,
        &template,
        &mut context,
        workspace,
    ) {
        return fatal_result;
    }

    // TS invariant: if there's a module scope opt-out, no functions should have been compiled
    if has_module_scope_opt_out {
        if !compiled_fns.is_empty() {
            let err =
                Diagnostics::from(diagnostics::invariant_unexpected_compiled_functions_when_module_scope_opt_out_present());
            if let Some(result) =
                handle_error(&err, None, context.opts.panic_threshold, &mut context.diagnostics)
            {
                return result;
            }
        }
        return CompileResult::Success { output: None, diagnostics: context.diagnostics };
    }

    // Convert compiled functions to owned oxc replacements (dropping the borrows of
    // `file.program`), resolving per-function gating. Dynamic gating from directives
    // (`use memo if(identifier)`) takes precedence over plugin-level gating; gating
    // only applies to 'original' (not 'outlined') functions. Mirrors the Babel path.
    let mut has_any_gating = false;
    let replacements: Vec<OxcReplacement<'a>> = compiled_fns
        .into_iter()
        .map(|cf| {
            let gating = if cf.kind == CompileSourceKind::Original {
                let dynamic_gating =
                    find_directives_dynamic_gating(cf.source.body_directives, &context.opts)
                        .ok()
                        .flatten()
                        .map(|r| r.gating);
                dynamic_gating.or_else(|| context.opts.gating.clone())
            } else {
                None
            };
            let referenced_before_declaration = if gating.is_some() {
                has_any_gating = true;
                matches!(&cf.source.fn_node,
                    FunctionNode::Function(function) if function.is_function_declaration()
                    && function.id.as_ref().and_then(|id| id.symbol_id.get()).is_some_and(|symbol| {
                        semantic.scoping().get_resolved_references(symbol).any(|reference| {
                            semantic.nodes().get_node(reference.node_id()).kind().span().start < function.span.start
                        })
                    }))
            } else {
                false
            };
            OxcReplacement {
                fn_scope_id: cf.source.fn_scope_id,
                fn_span: cf
                    .source
                    .fn_start
                    .zip(cf.source.fn_end)
                    .map_or(SPAN, |(start, end)| Span::new(start, end)),
                original_kind: cf.source.original_kind,
                codegen_fn: cf.codegen_fn,
                gating,
                referenced_before_declaration,
            }
        })
        .collect();

    if has_any_gating {
        context.init_from_scope(&scope);
    }

    // Drop the discovery results (and their borrows of `file.program`).
    drop(queue);

    // `output` is `None` when nothing was compiled — always so in lint mode, which
    // applies nothing. Substituting each compiled function for its original
    // (matched by the function's scope) is also what inserts the memo-cache /
    // gating imports, so (matching TS `addImportsToProgram`) they're added only
    // when there are replacements.
    let diagnostics = std::mem::take(&mut context.diagnostics);
    let output = if replacements.is_empty() {
        None
    } else {
        Some(Box::new(CompileOutput { replacements, context }))
    };
    CompileResult::Success { output, diagnostics }
}
