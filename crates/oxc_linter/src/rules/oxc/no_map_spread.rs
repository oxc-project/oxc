use std::ops::Deref;

use itertools::Either;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_allocator::ArenaVec;
use oxc_ast::{
    AstKind, FunctionKind,
    ast::{
        ArrayExpression, ArrayExpressionElement, CallExpression, Expression, ObjectExpression,
        ObjectPropertyKind, ReturnStatement,
    },
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::{LabeledSpan, OxcDiagnostic};
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{ReferenceId, ScopeId, SymbolId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::node::NodeId;

use crate::{
    AstNode,
    ast_util::{is_method_call, leftmost_identifier_reference},
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{DefaultRuleConfig, Rule},
};

fn no_map_spread_diagnostic(
    map_call: Span,
    spread: &Spread<'_, '_>,
    returned_span: Option<Span>,
) -> OxcDiagnostic {
    let mut spread_labels = spread.spread_spans().peekable();
    let first_span = spread_labels.next().expect("at least one spread");
    let first_message = if spread_labels.peek().is_none() {
        "This spread allocates a new value on each iteration"
    } else {
        "These spreads allocate new values on each iteration"
    };
    let first = first_span.label(first_message);
    let others = spread_labels.map(LabeledSpan::from);

    let returned_label = returned_span
        .filter(|span| !span.contains_inclusive(spread.span()))
        .map(|span| span.label("Map returns the spread here"));

    let diagnostic =
        match spread {
            // Obj
            Spread::Object(_) => OxcDiagnostic::warn(
                "Spreading to modify object properties in `map` calls is inefficient",
            )
            .with_labels([map_call.label("This map call spreads an object"), first])
            .with_help(
                "If in-place mutation is acceptable, use `Object.assign` or direct property assignment instead of spreading",
            )
            .with_note(
                "`Object.assign` mutates the first argument. Disable this rule if copy-on-write behavior is required.",
            ),
            // Array
            Spread::Array(_) => OxcDiagnostic::warn(
                "Spreading to modify array elements in `map` calls is inefficient",
            )
            .with_labels([map_call.label("This map call spreads an array"), first])
            .with_help(
                "If in-place mutation is acceptable, use `push` (or `concat` when semantics match) instead of spreading",
            )
            .with_note(
                "`push` mutates the array. `concat` returns a new array and is not equivalent for every iterable.",
            ),
        };

    diagnostic.and_labels(others).and_labels(returned_label)
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoMapSpreadConfig {
    /// Ignore mapped arrays that are re-read after the `map` call.
    ///
    /// Re-used arrays may rely on shallow copying behavior to avoid mutations.
    /// In these cases, `Object.assign` is not really more performant than spreads.
    ignore_rereads: bool,
    /// Ignore maps on arrays passed as parameters to a function.
    ///
    /// This option is enabled by default to better avoid false positives. It
    /// comes at the cost of potentially missing spreads that are inefficient.
    /// We recommend turning this off in your `.oxlintrc.json` files.
    ///
    /// #### Examples
    ///
    /// Examples of **incorrect** code for this rule when `ignoreArgs` is `true`:
    /// ```ts
    /// /* "oxc/no-map-spread": ["error", { "ignoreArgs": true }] */
    /// function foo(arr) {
    ///     let arr2 = arr.filter(x => x.a > 0);
    ///     return arr2.map(x => ({ ...x }));
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule when `ignoreArgs` is `true`:
    /// ```ts
    /// /* "oxc/no-map-spread": ["error", { "ignoreArgs": true }] */
    /// function foo(arr) {
    ///     return arr.map(x => ({ ...x }));
    /// }
    /// ```
    ignore_args: bool,
    // todo: ignore_arrays?
}

// NOTE: not boxing the config for now because of how small it is. If we add
// more than 16 bytes of options, we need to add a box back.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoMapSpread(NoMapSpreadConfig);

impl Deref for NoMapSpread {
    type Target = NoMapSpreadConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<NoMapSpreadConfig> for NoMapSpread {
    fn from(config: NoMapSpreadConfig) -> Self {
        Self(config)
    }
}

impl Default for NoMapSpreadConfig {
    fn default() -> Self {
        Self { ignore_rereads: true, ignore_args: true }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow the use of object or array spreads in
    /// [`Array.prototype.map`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/map)
    /// and
    /// [`Array.prototype.flatMap`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/flatMap)
    /// to add properties/elements to array items.
    ///
    /// This rule only seeks to report cases where the spread operator is used
    /// to merge objects or arrays, not where it is used to copy them.
    ///
    /// ### Why is this bad?
    ///
    /// Spreading is commonly used to add properties to objects in an array or
    /// to combine several objects together. Unfortunately, spreads incur a
    /// re-allocation for a new object, plus `O(n)` memory copies.
    ///
    /// ```ts
    /// // each object in scores gets shallow-copied. Since `scores` is never
    /// // reused, spreading is inefficient.
    /// function getDisplayData() {
    ///     const scores: Array<{ username: string, score: number }> = getScores();
    ///     const displayData = scores.map(score => ({ ...score, rank: getRank(score) }));
    ///     return displayData
    /// }
    /// ```
    ///
    /// Unless you expect objects in the mapped array to be mutated later, it is
    /// better to use [`Object.assign`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/assign).
    ///
    /// ```ts
    /// // `score` is mutated in place and is more performant.
    /// function getDisplayData() {
    ///     const scores: Array<{ username: string, score: number }> = getScores();
    ///     const displayData = scores.map(score => Object.assign(score, { rank: getRank(score) }));
    ///     return displayData
    /// }
    /// ```
    ///
    /// ### Protecting from Mutations
    /// There are valid use cases for spreading objects in `map` calls,
    /// specifically when you want consumers of returned arrays to be able to
    /// mutate them without affecting the original data. This rule makes a
    /// best-effort attempt to avoid reporting on these cases.
    ///
    /// Spreads on class instance properties are completely ignored:
    /// ```ts
    /// class AuthorsDb {
    ///     #authors = [];
    ///     public getAuthorsWithBooks() {
    ///         return this.#authors.map(author => ({
    ///             // protects against mutations, giving the callee their own
    ///             // deep(ish) copy of the author object.
    ///             ...author,
    ///             books: getBooks(author)
    ///         }));
    ///     }
    /// }
    /// ```
    ///
    /// Spreads on arrays that are re-read after the `map` call are also ignored
    /// by default. Configure this behavior with the `ignoreRereads` option.
    ///
    /// ```
    /// /* "oxc/no-map-spread": ["error", { "ignoreRereads": true }] */
    /// const scores = getScores();
    /// const displayData = scores.map(score => ({ ...score, rank: getRank(score) }));
    /// console.log(scores); // scores is re-read after the map call
    /// ```
    ///
    /// #### Arrays
    ///
    /// In the case of array spreads,
    /// [`Array.prototype.concat`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/concat)
    /// or
    /// [`Array.prototype.push`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/push)
    /// should be used wherever possible. These have slignly different semantics
    /// than array spreads, since spreading works on iterables while `concat`
    /// and `push` work only on arrays.
    ///
    /// ```ts
    /// let arr = [1, 2, 3];
    /// let set = new Set([4])
    ///
    /// let a = [...arr, ...set]; // [1, 2, 3, 4]
    /// let b = arr.concat(set);  // [1, 2, 3, Set(1)]
    ///
    /// // Alternative that is more performant than spreading but still has the
    /// // same semantics. Unfortunately, it is more verbose.
    /// let c = arr.concat(Array.from(set)); // [1, 2, 3, 4]
    ///
    /// // You could also use `Symbol.isConcatSpreadable`
    /// set[Symbol.isConcatSpreadable] = true;
    /// let d = arr.concat(set); // [1, 2, 3, 4]
    /// ```
    ///
    /// ### Fix Suggestions
    /// This rule can suggest fixes for violations caused by object spreads, but
    /// does not fix arrays. Object spreads can get replaced with
    /// [`Object.assign`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/assign). Array fixing may be added in the future.
    ///
    /// Object expressions with a single element (the spread) are not fixed.
    /// ```js
    /// arr.map(x => ({ ...x })) // not fixed
    /// ```
    ///
    /// Object expressions with "normal" properties before the spread are not
    /// fixed, because preserving semantics with `Object.assign` requires
    /// allocating a new object.
    /// ```js
    /// arr.map(({ x, y }) => ({ x, ...y })) // not fixed
    /// ```
    ///
    /// A suggestion (using `--fix-suggestions`) is provided when a spread is
    /// the first property in an object. This fix mutates the spread identifier,
    /// meaning it could have unintended side effects.
    /// ```js
    /// // before
    /// arr.map(({ x, y }) => ({ ...x, y }))
    /// arr.map(({ x, y }) => ({ ...x, y }))
    ///
    /// // after
    /// arr.map(({ x, y }) => (Object.assign(x, { y })))
    /// arr.map(({ x, y }) => (Object.assign(x, y)))
    /// ```
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// const arr = [{ a: 1 }, { a: 2 }, { a: 3 }];
    /// const arr2 = arr.map(obj => ({ ...obj, b: obj.a * 2 }));
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// const arr = [{ a: 1 }, { a: 2 }, { a: 3 }];
    /// arr.map(obj => Object.assign(obj, { b: obj.a * 2 }));
    ///
    /// // instance properties are ignored
    /// class UsersDb {
    ///   #users = [];
    ///   public get users() {
    ///     // clone users, providing caller with their own deep(ish) copy.
    ///     return this.#users.map(user => ({ ...user }));
    ///   }
    /// }
    /// ```
    ///
    /// ```tsx
    /// function UsersTable({ users }) {
    ///   const usersWithRoles = users.map(user => ({ ...user, role: getRole(user) }));
    ///
    ///   return (
    ///     <table>
    ///       {usersWithRoles.map(user => (
    ///         <tr>
    ///         <td>{user.name}</td>
    ///         <td>{user.role}</td>
    ///         </tr>
    ///       ))}
    ///       <tfoot>
    ///         <tr>
    ///           {/* re-read of users */}
    ///           <td>Total users: {users.length}</td>
    ///         </tr>
    ///       </tfoot>
    ///     </table>
    ///   )
    /// }
    /// ```
    ///
    /// ### References
    /// - [ECMA262 - Object spread evaluation semantics](https://262.ecma-international.org/15.0/index.html#sec-runtime-semantics-propertydefinitionevaluation)
    /// - [JSPerf - `concat` vs array spread performance](https://jsperf.app/pihevu)
    NoMapSpread,
    oxc,
    perf,
    conditional_suggestion,
    config = NoMapSpreadConfig,
    version = "0.11.0",
    short_description = "Disallow object or array spreads in `Array.prototype.map` and `Array.prototype.flatMap` to add properties or elements to array items.",
);

const MAP_FN_NAMES: [&str; 2] = ["map", "flatMap"];

impl Rule for NoMapSpread {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        // Find `<expr>.map(<callback>)` calls.
        // look for both `map` and `flatMap`
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };
        let Some(mapper) = get_map_callback(call_expr) else {
            return;
        };

        // object and array literals with spread properties
        let mut spreads = Vec::new();
        // Look for return statements that contain an object or array spread.
        let visitor = SpreadInReturnVisitor::<'a, '_>::iter_spreads(ctx, mapper, |spread| {
            // SAFETY: references to arena-allocated objects are valid for the
            // lifetime of the arena. Unfortunately, `AsRef` on `ArenaRow<'a, T>`
            // returns a reference with a lifetime of 'self instead of 'a.
            spreads.push(unsafe { std::mem::transmute::<Spread<'a, '_>, Spread<'a, 'a>>(spread) });
        });
        let returned_span = visitor.and_then(|v| v.return_span);
        if spreads.is_empty() {
            return;
        }

        match leftmost_identifier_reference(&call_expr.callee) {
            Ok(ident) => {
                let reference_id = ident.reference_id();
                if self.is_ignored_map_call(ctx, ident.name.as_str(), reference_id, call_expr.span)
                {
                    return;
                }
            }
            // Mapped class properties likely have their elements spread to
            // avoid side effects on the class instance.
            Err(Expression::ThisExpression(_)) => return,
            Err(_) => {}
        }

        let map_call_site = match &call_expr.callee {
            Expression::StaticMemberExpression(mem) => mem.property.span,
            Expression::ComputedMemberExpression(mem) => mem.expression.span(),
            Expression::PrivateFieldExpression(mem) => mem.field.span,
            Expression::ChainExpression(chain) => chain.expression.span(),
            expr => expr.span(),
        };

        for spread in spreads {
            let diagnostic = no_map_spread_diagnostic(map_call_site, &spread, returned_span);
            if let Some(obj) = spread.as_object() {
                debug_assert!(!obj.properties.is_empty());
                if obj.properties.len() > 1
                    && obj.properties.first().is_some_and(ObjectPropertyKind::is_spread)
                {
                    ctx.diagnostic_with_suggestion(diagnostic, |fixer| {
                        fix_spread_to_object_assign(fixer, obj)
                    });
                } else {
                    ctx.diagnostic(diagnostic);
                }
            } else {
                ctx.diagnostic(diagnostic);
            }
        }
    }
}

impl NoMapSpread {
    /// Spreads returned from `map` (et. al.) are not violations if
    /// 1. `map` is a custom user-defined function
    /// 2. the array being mapped is read after mapping and `ignore_rereads` is
    ///    enabled.
    fn is_ignored_map_call(
        &self,
        ctx: &LintContext<'_>,
        name: &str,
        reference_id: ReferenceId,
        call_site: Span,
    ) -> bool {
        let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id() else {
            return false;
        };
        // Call is to a self-defined `map` call.
        if MAP_FN_NAMES.contains(&name) {
            // TODO: use symbolflags to check if function. Note that
            // SymbolFlags::ArrowFunction was removed.
            // TODO: ignore `const map = Array.prototype.map`
            return true;
        }

        if self.ignore_args {
            let declaration = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
            if matches!(declaration.kind(), AstKind::FormalParameter(_)) {
                return true;
            }
        }

        self.ignore_rereads && has_reads_after(ctx, reference_id, symbol_id, call_site)
    }
}

/// Check if a symbol has any read references that occur after `span`. `span` is
/// the location of the reference identified by `reference_id`.
fn has_reads_after(
    ctx: &LintContext<'_>,
    reference_id: ReferenceId,
    symbol_id: SymbolId,
    span: Span,
) -> bool {
    let symbols = ctx.scoping();
    let nodes = ctx.nodes();
    symbols
        // skip the reference within the spread itself
        .get_resolved_reference_ids(symbol_id)
        .iter()
        .filter(|id| **id != reference_id)
        .map(|id| symbols.get_reference(*id))
        // we don't care if the symbol is overwritten
        .filter(|r| r.is_read())
        // Find where the symbol was declared
        .map(|r| nodes.get_node(r.node_id())) //
        .any(|node| node.span().end > span.end)
}

fn get_map_callback<'a, 'b>(call_expr: &'b CallExpression<'a>) -> Option<FunctionKind<'a, 'b>> {
    if !is_method_call(call_expr, None, Some(&MAP_FN_NAMES), Some(1), Some(1)) {
        return None;
    }

    let arg = call_expr.arguments.first()?.as_expression()?.get_inner_expression();
    match arg {
        Expression::ArrowFunctionExpression(arrow) => Some(FunctionKind::Arrow(arrow)),
        Expression::FunctionExpression(function) => Some(FunctionKind::Function(function)),
        _ => None,
    }
}

fn fix_spread_to_object_assign<'a>(
    fixer: RuleFixer<'_, 'a>,
    obj: &ObjectExpression<'a>,
) -> RuleFix {
    use oxc_allocator::{Allocator, CloneIn};
    use oxc_ast::builder::DummyAstBuilder;
    use oxc_span::SPAN;

    if obj.properties.len() <= 1 {
        return fixer.noop();
    }

    let alloc = Allocator::default();
    let ast = DummyAstBuilder::new(&alloc);

    // almost always overshoots, but will not re-alloc, so it's more performant
    // than creating an empty vec.
    // let mut args = ast.vec_with_capacity::<Argument>(obj.properties.len());
    let mut curr_obj_properties = ArenaVec::new_in(&ast);
    let mut codegen = fixer.codegen();
    let mut is_first = true;
    codegen.print_str("Object.assign(");

    for prop in &obj.properties {
        match prop {
            ObjectPropertyKind::ObjectProperty(_) | ObjectPropertyKind::MethodProperty(_) => {
                curr_obj_properties.push(prop.clone_in(&alloc));
            }
            ObjectPropertyKind::SpreadProperty(spread) => {
                if !curr_obj_properties.is_empty() {
                    let properties =
                        std::mem::replace(&mut curr_obj_properties, ArenaVec::new_in(&ast));
                    let obj_arg = Expression::new_object_expression(SPAN, properties, &ast);
                    if is_first {
                        is_first = false;
                    } else {
                        codegen.print_str(", ");
                    }
                    codegen.print_expression(&obj_arg);
                }
                if is_first {
                    is_first = false;
                } else {
                    codegen.print_str(", ");
                }
                codegen.print_expression(&spread.argument);
            }
        }
    }

    if !curr_obj_properties.is_empty() {
        if !is_first {
            codegen.print_str(", ");
        }
        let properties = std::mem::replace(&mut curr_obj_properties, ArenaVec::new_in(&ast));
        let obj_arg = Expression::new_object_expression(SPAN, properties, &ast);
        codegen.print_expression(&obj_arg);
    }
    codegen.print_ascii_byte(b')');

    // TODO: expand replaced span to outer paren parent to replace wrapped
    // parenthesis in implicit arrow returns. Blocked by AST node IDs not yet in
    // each node.
    fixer.replace(*obj.span, codegen.into_source_text())
}

enum Spread<'a, 'b> {
    Object(&'b ObjectExpression<'a>),
    Array(&'b ArrayExpression<'a>),
}

impl<'a, 'b> Spread<'a, 'b> {
    #[inline]
    fn as_object(&self) -> Option<&'b ObjectExpression<'a>> {
        match self {
            Spread::Object(obj) => Some(obj),
            Spread::Array(_) => None,
        }
    }

    fn spread_spans(&self) -> impl Iterator<Item = Span> + '_ {
        match self {
            Spread::Object(obj) => {
                Either::Left(obj.properties.iter().filter_map(|prop| match prop {
                    ObjectPropertyKind::SpreadProperty(spread) => Some(spread.span()),
                    ObjectPropertyKind::ObjectProperty(_)
                    | ObjectPropertyKind::MethodProperty(_) => None,
                }))
            }
            Spread::Array(arr) => {
                Either::Right(arr.elements.iter().filter_map(|elem| match elem {
                    ArrayExpressionElement::SpreadElement(spread) => Some(spread.span()),
                    _ => None,
                }))
            }
        }
    }
}

impl GetSpan for Spread<'_, '_> {
    fn span(&self) -> Span {
        match self {
            Spread::Object(obj) => obj.span(),
            Spread::Array(arr) => arr.span(),
        }
    }
}

struct SpreadInReturnVisitor<'a, 'ctx, F> {
    ctx: &'ctx LintContext<'a>,
    cb: F,
    cb_scope_id: ScopeId,
    is_in_return: bool,
    /// Declarations currently being visited while following identifiers
    /// returned from the map callback.
    visiting_declarations: Vec<NodeId>,
    /// Span covering returned expression. [`None`] when not in a return
    /// statement or no value is being returned (e.g. `return;`, but not `return
    /// undefined;`).
    return_span: Option<Span>,
}

impl<'a, 'ctx, F> SpreadInReturnVisitor<'a, 'ctx, F>
where
    F: FnMut(Spread<'a, '_>),
{
    fn iter_spreads(
        ctx: &'ctx LintContext<'a>,
        map_cb: FunctionKind<'a, '_>,
        cb: F,
    ) -> Option<Self> {
        let (mut visitor, body) = match map_cb {
            FunctionKind::Arrow(f) => {
                let mut visitor = Self {
                    ctx,
                    cb,
                    cb_scope_id: f.scope_id(),
                    is_in_return: f.is_expression(),
                    visiting_declarations: Vec::new(),
                    return_span: f.is_expression().then(|| f.body.span()),
                };
                visitor.visit_arrow_function_body(&f.body);
                return Some(visitor);
            }
            FunctionKind::Function(f) => {
                let body = f.body.as_deref()?;
                (
                    Self {
                        ctx,
                        cb,
                        cb_scope_id: f.scope_id(),
                        is_in_return: false,
                        visiting_declarations: Vec::new(),
                        return_span: None,
                    },
                    body,
                )
            }
        };

        visitor.visit_function_body(body);
        Some(visitor)
    }

    fn visit_kind(&mut self, kind: AstKind<'a>) {
        match kind {
            AstKind::VariableDeclaration(d) => self.visit_variable_declaration(d),
            AstKind::VariableDeclarator(d) => self.visit_variable_declarator(d),
            _ => { /* not needed for the checks we want */ }
        }
    }
}

impl<'a, F> VisitJs<'a> for SpreadInReturnVisitor<'a, '_, F>
where
    F: FnMut(Spread<'a, '_>),
{
    fn visit_return_statement(&mut self, stmt: &ReturnStatement<'a>) {
        self.is_in_return = true;
        self.return_span = stmt.argument.as_ref().map(GetSpan::span);

        walk_js::walk_return_statement(self, stmt);

        self.is_in_return = false;
        // NOTE: do not clear `return_span` here. We want to keep the last
        // encountered `return` for reporting.
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.is_in_return {
            return;
        }
        match expr.get_inner_expression() {
            // base cases
            Expression::ObjectExpression(obj) => self.visit_object_expression(obj),
            Expression::ArrayExpression(arr) => self.visit_array_expression(arr),
            // recursive cases
            Expression::ConditionalExpression(cond) => {
                self.visit_expression(&cond.consequent);
                self.visit_expression(&cond.alternate);
            }
            Expression::SequenceExpression(expr) => {
                if let Some(last) = expr.expressions.last() {
                    self.visit_expression(last);
                }
            }
            Expression::LogicalExpression(expr) => self.visit_logical_expression(expr),

            // check if identifier is a reference to a spread-initialized
            // variable declared within the map callback.
            Expression::Identifier(ident) => {
                let Some(symbol_id) =
                    self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
                else {
                    return;
                };
                let declaration_scope = self.ctx.scoping().symbol_scope_id(symbol_id);

                // symbol is not declared within the mapper callback
                if declaration_scope != self.cb_scope_id
                    && !self
                        .ctx
                        .scoping()
                        .scope_is_descendant_of(declaration_scope, self.cb_scope_id)
                {
                    return;
                }

                // Multiple bindings in the same declaration can reference
                // one another in default values. Avoid recursively revisiting
                // their declaration (and self-referential declarations).
                let declaration_id = self.ctx.scoping().symbol_declaration(symbol_id);
                if self.visiting_declarations.contains(&declaration_id) {
                    return;
                }
                self.visiting_declarations.push(declaration_id);

                // walk the declaration
                let declaration_node = self.ctx.nodes().get_node(declaration_id);
                self.visit_kind(declaration_node.kind());
                let popped = self.visiting_declarations.pop();
                debug_assert_eq!(popped, Some(declaration_id));
            }
            _ => {}
        }
    }

    fn visit_object_expression(&mut self, obj: &ObjectExpression<'a>) {
        if self.is_in_return
            && obj
                .properties
                .iter()
                .any(|prop| matches!(prop, ObjectPropertyKind::SpreadProperty(_)))
        {
            (self.cb)(Spread::Object(obj));
        }
    }

    fn visit_array_expression(&mut self, arr: &ArrayExpression<'a>) {
        if self.is_in_return
            && arr
                .elements
                .iter()
                .any(|prop| matches!(prop, ArrayExpressionElement::SpreadElement(_)))
        {
            (self.cb)(Spread::Array(arr));
        }
    }
}

#[test]
fn test() {
    use serde_json::json;

    use crate::{
        fixer::FixKind,
        tester::{ExpectFixTestCase, Tester},
    };

    let pass = vec![
        ("let a = b.map(x => x)", None),
        ("let b = []; let a = b.map(x => ({ ...x })); console.log(b)", None),
        ("let a = b.map(x => Object.assign(x, { foo: { ...x.foo, bar }}))", None),
        (
            "class Foo {
                #arr = []
                id = 0
                public get arr() {
                    return this.#arr.map(x => ({ ...x, id: this.id }))
                }
            }",
            None,
        ),
        // class members are ignored
        ("this.foo.map(x => ({ ...x }))", None),
        ("this.#foo.map(x => ({ ...x }))", None),
        // indirection
        (
            // Spread does not occur within `map`
            "let extras = { ...foo, ...bar }; let a = b.map(x => extras)",
            None,
        ),
        // user-defined map functions are ignored
        ("function map(f) {}; map(x => ({ ...x }))", None),
        ("function flatMap(f) {}; flatMap(x => ({ ...x }))", None),
        // ignoreArgs
        ("function foo(a) { return a.map(x => ({ ...(x ?? y) })) }", None),
        ("const foo = a => a.map(x => ({ ...(x ?? y) }))", None),
        (
            "const ids = result.map(obj => {
                const { item: { id, alias = id } = {} } = obj;
                return alias;
            });",
            None,
        ),
    ];

    let fail = vec![
        // basic objects
        ("let a = b.map(x => ({ ...x }))", None),
        ("let a = b.map(x => ({ ...x, ...y }))", None),
        ("let b = []; let a = b.map(x => ({ ...x }))", None),
        ("let a = b.map(x => { return { ...x } })", None),
        // basic arrays
        ("let a = b.map(x => [ ...x ])", None),
        ("let a = b.map(x => [ ...x, ...y ])", None),
        ("let a = b.map(x => { return [ ...x ] })", None),
        // map (et. al.) variations
        ("a.map?.(x => ({ ...x }))", None),
        ("let a = b.flatMap(x => ({ ...x }))", None),
        // rereads
        (
            "let a = b.map(x => ({ ...x })); console.log(b)",
            Some(json!([{ "ignoreRereads": false }])),
        ),
        ("let b = []; console.log(b); let a = b.map(x => ({ ...x }));", None),
        // indirection
        ("let a = b.map(x => { let x2 = { ...x }; return x2; })", None),
        ("let a = b.map(x => { let x2 = { ...x }; let x3 = x2; return x3; })", None),
        (
            "let a = b.map(x => {
            let y = { ...x };
            if (y.foo) {
                return y;
            } else {
             return x;
            }
        })",
            None,
        ),
        // conditionals and other "outer" expressions
        ("let a = b.map(x => someCond ? { ...x, foo: true } : { ...x, foo: false })", None),
        ("let a = b.map( ({ x, y }) => ({ ...(cond ? x : y) }) )", None),
        ("const b = a.map((x, i) => y ? { ...x, i } : x)", None),
        ("const b = a.map((x, i) => y ? x : { ...x, i })", None),
        ("let a = b.map(x => (0, { ...x }))", None),
        ("let a = b.map(({ x, y }) => (x ?? { ...y }))", None),
        ("let a = b.map((x => ({ ...x }))) as MyCustomMapper", None),
        // make sure reported spans are nice
        // map call variations
        ("foo().map(x => ({ ...x }))", None),
        ("foo[1].map(x => ({ ...x }))", None),
        ("foo?.bar?.map(x => ({ ...x }))", None),
        ("(foo ?? bar).map(x => ({ ...x }))", None),
        ("obj.#foo.map(x => ({ ...x }))", None),
        // spread variations
        ("a.map(x => ({ ...x.y }))", None),
        ("a.map(x => ({ ...x[y] }))", None),
        ("a.map(x => ({ ...(x ?? y) }))", None),
        // ignoreArgs
        (
            "function foo(a) { return a.map(x => ({ ...(x ?? y) })) }",
            Some(json!([{ "ignoreArgs": false }])),
        ),
        ("const foo = a => a.map(x => ({ ...(x ?? y) }))", Some(json!([{ "ignoreArgs": false }]))),
        (
            "const ids = result.map(obj => {
                const { a = { ...obj }, b = a } = obj;
                return b;
            });",
            None,
        ),
    ];

    let fix: Vec<ExpectFixTestCase> = vec![
        // single spreads cannot be fixed with `Object.assign`. We'll assume the
        // spread is happening intentionally, to force a shallow clone. Maybe we
        // shouldn't even report these cases?
        ("let a = b.map(x => ({ ...x }))", "let a = b.map(x => ({ ...x }))").into(),
        // two
        (
            "let a = b.map(({ x, y }) => ({ ...x, ...y }))",
            "let a = b.map(({ x, y }) => (Object.assign(x, y)))",
        )
        .into(),
        (
            "let a = b.map(({ x, y }) => { return { ...x, ...y }; })",
            "let a = b.map(({ x, y }) => { return Object.assign(x, y); })",
        )
        .into(),
        (
            "let a = b.map(({ x, y }) => ({ x, ...y }))",
            "let a = b.map(({ x, y }) => ({ x, ...y }))",
        )
        .into(),
        (
            "let a = b.map(({ x, y }) => ({ ...x, y }))",
            "let a = b.map(({ x, y }) => (Object.assign(x, { y })))",
        )
        .into(),
        // three
        (
            "let a = b.map(({ x, y, z }) => ({ ...x, y, z }))",
            "let a = b.map(({ x, y, z }) => (Object.assign(x, {
	y,
	z
})))",
        )
        .into(),
        (
            "let a = b.map(({ x, y, z }) => ({ x, ...y, z }))",
            "let a = b.map(({ x, y, z }) => ({ x, ...y, z }))",
        )
        .into(),
        (
            "let a = b.map(({ x, y, z }) => ({ x, y, ...z }))",
            "let a = b.map(({ x, y, z }) => ({ x, y, ...z }))",
        )
        .into(),
        (
            "head.push({ link: [...assets.js.map((attrs: any) => ({ rel: 'modulepreload', ...attrs }))] })",
            "head.push({ link: [...assets.js.map((attrs: any) => ({ rel: 'modulepreload', ...attrs }))] })",
            None,
            FixKind::SafeFix,
        )
        .into(),
    ];

    Tester::new(NoMapSpread::NAME, NoMapSpread::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
