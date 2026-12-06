use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        BindingPattern, Expression, FunctionType, MethodDefinitionKind, TSType, TSTypeAnnotation,
        TSTypeName, TSTypeParameterInstantiation, TSTypeReference,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{
        get_function_nearest_jsdoc_node, is_duplicated_special_tag, is_missing_special_tag,
        should_ignore_as_avoid, should_ignore_as_class_avoid, should_ignore_as_custom_skip,
        should_ignore_as_internal, should_ignore_as_private,
    },
};

fn missing_returns_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing JSDoc @{tag_name} declaration."))
        .with_help(format!("Add a `@{tag_name}` tag to the JSDoc comment."))
        .with_label(span)
}

fn duplicate_returns_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Found more than one @{tag_name} declaration."))
        .with_help(format!("Remove the redundant `@{tag_name}` tag."))
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireReturns(Box<RequireReturnsConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireReturnsConfig {
    /// Tags that exempt functions from requiring `@returns`.
    exempted_by: Vec<String>,
    /// Whether to check constructor methods.
    check_constructors: bool,
    /// Whether to check getter methods.
    check_getters: bool,
    /// Whether to require a `@returns` tag even if the function doesn't return a value.
    force_require_return: bool,
    /// Whether to require a `@returns` tag for async functions.
    force_returns_with_async: bool,
    /// Whether to enable the fixer, which adds an empty `@returns` tag.
    enable_fixer: bool,
}

impl Default for RequireReturnsConfig {
    fn default() -> Self {
        Self {
            exempted_by: default_exempted_by(),
            check_constructors: false,
            check_getters: true,
            force_require_return: false,
            force_returns_with_async: false,
            enable_fixer: false,
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires that return statements are documented.
    /// Will also report if multiple `@returns` tags are present.
    ///
    /// ### Why is this bad?
    ///
    /// The rule is intended to prevent the omission of `@returns` tag when necessary.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** Foo. */
    /// function quux () { return foo; }
    ///
    /// /**
    ///  * @returns Foo!
    ///  * @returns Foo?
    ///  */
    /// function quux () { return foo; }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @returns Foo. */
    /// function quux () { return foo; }
    /// ```
    RequireReturns,
    jsdoc,
    pedantic,
    recommended,
    conditional_fix,
    config = RequireReturnsConfig,
    version = "0.4.0",
    short_description = "Requires that return statements are documented with `@returns`.",
);

impl Rule for RequireReturns {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        // Step 1. Collect functions to check
        // In this rule, existence of `return` statement differs the behavior.
        // Search `ReturnStatement` when visiting `Function` requires a lot of work.
        // Instead, we collect all functions and their attributes first.

        // Value of map: (AstNode, Attrs: (isAsync, hasReturnValue))
        let mut functions_to_check = FxHashMap::default();
        'visit_node: for node in ctx.nodes() {
            match node.kind() {
                AstKind::Function(func) => {
                    let attrs = if func.r#type == FunctionType::TSDeclareFunction {
                        declared_return_attrs(func.return_type.as_deref(), func.r#async)
                    } else {
                        (func.r#async, false)
                    };
                    functions_to_check.insert(node.id(), (node, attrs));
                }
                AstKind::ArrowFunctionExpression(arrow_func) => {
                    functions_to_check.insert(
                        node.id(),
                        (
                            node,
                            if let Some(expr) = arrow_func.get_expression() {
                                is_promise_resolve_with_value(expr, ctx)
                                    .map_or((arrow_func.r#async, true), |v| (true, v))
                            } else {
                                (arrow_func.r#async, false)
                            },
                        ),
                    );
                }
                // Update function attrs entry with checking `return` value.
                // If syntax is valid, parent function node should be found by looking up the tree.
                //
                // It may not be accurate if there are multiple `return` in a function like:
                // ```js
                // function foo(x) {
                //   if (x) return Promise.resolve(1);
                //   return 2;
                // }
                // ```
                // IMO: This is a fault of the original rule design...
                AstKind::ReturnStatement(return_stmt) => {
                    let mut current_node = node;
                    while !matches!(current_node.kind(), AstKind::Program(_)) {
                        let parent_node = ctx.nodes().parent_node(current_node.id());
                        match parent_node.kind() {
                            AstKind::Function(_) | AstKind::ArrowFunctionExpression(_) => {
                                // Ignore `return;`
                                let Some(argument) = &return_stmt.argument else {
                                    continue 'visit_node;
                                };

                                functions_to_check.entry(parent_node.id()).and_modify(|e| {
                                    // If `return somePromise` is found, treat this function as async
                                    match is_promise_resolve_with_value(argument, ctx) {
                                        Some(v) => e.1 = (true, v),
                                        None => e.1 = (e.1.0, true),
                                    }
                                });
                                continue 'visit_node;
                            }
                            _ => {
                                current_node = parent_node;
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        // Step 2. Check collected functions
        for (node, (is_async, has_return_value)) in functions_to_check.values() {
            let Some(func_def_node) = get_function_nearest_jsdoc_node(node, ctx) else {
                continue;
            };
            // If no JSDoc is found, skip
            let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), func_def_node) else {
                continue;
            };

            let config = &self.0;
            let settings = &ctx.settings().jsdoc;
            // If JSDoc is found but safely ignored, skip
            if should_ignore_as_custom_skip(jsdoc)
                || should_ignore_as_avoid(jsdoc, settings, &config.exempted_by)
                || should_ignore_as_class_avoid(func_def_node, ctx, settings)
                || should_ignore_as_private(jsdoc, settings)
                || should_ignore_as_internal(jsdoc, settings)
            {
                continue;
            }

            // If config disabled checking, skip
            if let AstKind::MethodDefinition(method_def) = func_def_node.kind() {
                match method_def.kind {
                    MethodDefinitionKind::Get if !config.check_getters => {
                        continue;
                    }
                    MethodDefinitionKind::Constructor if !config.check_constructors => {
                        continue;
                    }
                    _ => {}
                }
            }

            let resolved_returns_tag_name = settings.resolve_tag_name("returns");
            // The span of the whole JSDoc comment, including `/**` and `*/`.
            let comment_span = Span::new(jsdoc.span.start - 3, jsdoc.span.end + 2);

            if is_duplicated_special_tag(jsdoc.tags(), resolved_returns_tag_name).is_some() {
                ctx.diagnostic(duplicate_returns_diagnostic(
                    resolved_returns_tag_name,
                    comment_span,
                ));
            }

            if !config.force_require_return &&
            // If sync, no return value, skip
            (!has_return_value && !is_async)
            {
                continue;
            }
            if !config.force_require_return && !config.force_returns_with_async &&
                // If async, no resolve value, skip
                (!has_return_value && *is_async)
            {
                continue;
            }

            if is_missing_special_tag(jsdoc.tags(), resolved_returns_tag_name) {
                let diagnostic =
                    missing_returns_diagnostic(resolved_returns_tag_name, comment_span);
                match config
                    .enable_fixer
                    .then(|| add_tag_fix(jsdoc, comment_span, resolved_returns_tag_name, ctx))
                    .flatten()
                {
                    Some((offset, text)) => ctx.diagnostic_with_fix(diagnostic, |fixer| {
                        fixer.insert_text_before_range(Span::empty(offset), text)
                    }),
                    None => ctx.diagnostic(diagnostic),
                }
            }
        }
    }
}

/// Inserts ` * @{tag_name}` as a new line after the line of the last tag,
/// or before the closing `*/` line when there are no tags.
/// Returns `None` for a single-line JSDoc block.
fn add_tag_fix(
    jsdoc: &JSDoc,
    comment_span: Span,
    tag_name: &str,
    ctx: &LintContext,
) -> Option<(u32, String)> {
    let source_text = ctx.source_text();
    let comment = comment_span.source_text(source_text);
    if !comment.contains('\n') {
        return None;
    }

    let line_start = source_text[..comment_span.start as usize].rfind('\n').map_or(0, |i| i + 1);
    let column = comment_span.start as usize - line_start;
    let indent_char = match source_text.as_bytes()[line_start] {
        b'\t' => '\t',
        _ => ' ',
    };
    let indent = indent_char.to_string().repeat(column);

    let offset = match jsdoc.tags().last() {
        Some(tag) => {
            // After the line where the last tag starts
            let from = tag.kind.span.end as usize;
            from + source_text[from..].find('\n')?
        }
        // Before the line of the closing `*/`
        None => line_start_of(source_text, comment_span.end as usize - 2) - 1,
    };

    Some((u32::try_from(offset).ok()?, format!("\n{indent} * @{tag_name}")))
}

fn line_start_of(source_text: &str, offset: usize) -> usize {
    source_text[..offset].rfind('\n').map_or(0, |i| i + 1)
}

fn default_exempted_by() -> Vec<String> {
    vec!["inheritDoc".to_string(), "inheritdoc".to_string()]
}

/// - Some(true): `Promise` with value
/// - Some(false): `Promise` without value
/// - None: Not a `Promise` but some other expression
fn is_promise_resolve_with_value(expr: &Expression, ctx: &LintContext) -> Option<bool> {
    // `return new Promise(...)`
    if let Expression::NewExpression(new_expr) = expr.without_parentheses()
        && new_expr.callee.is_specific_id("Promise")
    {
        if is_void_type_arguments(new_expr.type_arguments.as_deref()) {
            return Some(false);
        }
        return new_expr
            .arguments
            // Get `new Promise(HERE, ...)`
            .first()
            // Expect `new Promise(() => {})` or `new Promise(function() {})`
            .and_then(|arg| match arg.as_expression() {
                Some(Expression::FunctionExpression(func)) => func.params.items.first(),
                Some(Expression::ArrowFunctionExpression(arrow_func)) => {
                    arrow_func.params.items.first()
                }
                _ => None,
            })
            // Retrieve symbol_id of resolver, `new Promise((HERE, ...) => {})`
            .and_then(|first_param| match &first_param.pattern {
                BindingPattern::BindingIdentifier(ident) => Some(ident),
                _ => None,
            })
            .and_then(|ident| {
                // Find all usages of promise resolver
                // It may not be accurate if there are multiple `resolve()` in a resolver like:
                // ```js
                // new Promise((resolve) => {
                //   if (x) return resolve();
                //   resolve(x)
                // })
                // ```
                // IMO: This is a fault of the original rule design...
                for resolve_ref in ctx.scoping().get_resolved_references(ident.symbol_id()) {
                    // Check if `resolve` is called with value
                    if let AstKind::CallExpression(call_expr) =
                        ctx.nodes().parent_kind(resolve_ref.node_id())
                        && !call_expr.arguments.is_empty()
                    {
                        return Some(true);
                    }
                }
                None
            })
            .or(Some(false));
    }

    // Tests do not cover `return Promise.xxx()`, but should be...?

    None
}

/// Returns `(is_async, has_return_value)` derived from a `TSDeclareFunction`'s return type.
fn declared_return_attrs(
    return_type: Option<&TSTypeAnnotation<'_>>,
    is_async: bool,
) -> (bool, bool) {
    let Some(annotation) = return_type else {
        return (is_async, false);
    };
    match &annotation.type_annotation {
        TSType::TSVoidKeyword(_) | TSType::TSUndefinedKeyword(_) | TSType::TSNeverKeyword(_) => {
            (is_async, false)
        }
        TSType::TSTypePredicate(predicate) if predicate.asserts => (is_async, false),
        TSType::TSTypeReference(type_ref) if is_void_promise_type(type_ref) => (true, false),
        _ => (is_async, true),
    }
}

fn is_void_type_arguments(type_arguments: Option<&TSTypeParameterInstantiation<'_>>) -> bool {
    type_arguments.is_some_and(|args| matches!(args.params.first(), Some(TSType::TSVoidKeyword(_))))
}

fn is_void_promise_type(type_ref: &TSTypeReference<'_>) -> bool {
    matches!(
        &type_ref.type_name,
        TSTypeName::IdentifierReference(ident) if ident.name == "Promise"
    ) && is_void_type_arguments(type_ref.type_arguments.as_deref())
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
			          /**
			           * @returns Foo.
			           */
			          function quux () {

			            return foo;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param md
			           */
			          const component = (md) => {
			            md.renderer.rules.fence = (...args) => {
			              const [tokens, index] = args;
			              return tokens[index];
			            };
			          };
			      ",
            None,
            None,
        ),
        (
            "
                      /**
                       * Random float in [min, max).
                       * @param {number} min - Minimum float value.
                       * @param {number} max - Maximum float value.
                       * @returns {number} Random float in [min, max).
                       */
                      function randomRange(min, max) {
                        return min + Math.random() * (max - min);
                      }
                  ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (bar) {
			            bar.filter(baz => {
			              return baz.corge();
			            })
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns Array
			           */
			          function quux (bar) {
			            return bar.filter(baz => {
			              return baz.corge();
			            })
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns Array
			           */
			          const quux = (bar) => bar.filter(({ corge }) => corge())
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @inheritdoc
			           */
			          function quux (foo) {
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @override
			           */
			          function quux (foo) {
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @constructor
			           */
			          function quux (foo) {
			            return true;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @implements
			           */
			          function quux (foo) {
			            return true;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @inheritDoc
			           */
			          function quux (foo) {
			            return true;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @override
			           */
			          export class A {
			            /**
			             *
			             */
			            quux (foo) {
			              return true;
			            }
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @override
			           */
			          function quux (foo) {

			            return foo;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @class
			           */
			          function quux (foo) {
			            return true;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @constructor
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {object}
			           */
			          function quux () {

			            return {a: foo};
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {object}
			           */
			          const quux = () => ({a: foo});
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {object}
			           */
			          const quux = () => {
			            return {a: foo}
			          };
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          const quux = () => {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {undefined}
			           */
			          function quux () {
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {undefined}
			           */
			          const quux = () => {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const quux = () => {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			      class Foo {
			        /**
			         *
			         */
			        constructor () {
			        }
			      }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			      const language = {
			        /**
			         * @param {string} name
			         */
			        set name(name) {
			          this._name = name;
			        }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			            return undefined;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			            return undefined;
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			            return;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {void}
			           */
			          function quux () {
			            return;
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /** @type {RequestHandler} */
			          function quux (req, res , next) {
			            return;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @returns {Promise}
			           */
			          async function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @returns {Promise}
			           */
			          async function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          async function quux () {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const quux = async function () {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const quux = async () => {}
			      ",
            None,
            None,
        ),
        (
            "
			      /** foo class */
			      class foo {
			        /** foo constructor */
			        constructor () {
			          // =>
			          this.bar = true;
			        }
			      }

			      export default foo;
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @type {MyCallback}
			           */
			          function quux () {

			          }
			      ",
            Some(serde_json::json!([
              {
                "exemptedBy": [
                  "type",
                ],
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * @param {array} a
			       */
			      async function foo(a) {
			        return;
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @function
			           */
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
                      /**
                       * Callback to get the order index of a property name based on compiled regex patterns.
                       * @callback OrderIndexGetter
                       * @param {string} propName Property name to check.
                       * @returns {number} Order index based on matching pattern, or length of patterns if no match.
                       */

                      /**
                       * Create a function that returns the order index of a property name based on
                       * compiled regex patterns. Returns pattern array length if no match found.
                       * @param {RegExp[]} compiledOrder - Compiled regex patterns in priority order.
                       * @returns {OrderIndexGetter} Function that takes a property name and returns its order index.
                       */
                      const createOrderIndexGetter = (compiledOrder) => (propName) => {
                        for (let i = 0; i < compiledOrder.length; i += 1) {
                          if (compiledOrder[i].test(propName)) {
                            return i;
                          }
                        }
                        return compiledOrder.length;
                      };
                  ",
            None,
            None,
        ),
        (
            "
                      /**
                       * Earlier doc.
                       * @returns {number} earlier
                       */

                      /**
                       * Function doc.
                       * @returns {number} actual
                       */
                      function quux () {
                        return 1;
                      }",
            None,
            None,
        ),
        (
            "
			          /**
			           * @callback
			           */
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @function
			           * @async
			           */
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @callback
			           * @async
			           */
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          class foo {
			            get bar() {
			              return 0;
			            }
			          }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": false,
              },
            ])),
            None,
        ),
        (
            "
			          class foo {
			            /** @returns zero */
			            get bar() {
			              return 0;
			            }
			          }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": true,
              },
            ])),
            None,
        ),
        (
            "
			          class foo {
			            /** @returns zero */
			            get bar() {
			              return 0;
			            }
			          }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": false,
              },
            ])),
            None,
        ),
        (
            "
			        class TestClass {
			          /**
			           *
			           */
			          constructor() { }
			        }
			        ",
            None,
            None,
        ),
        (
            "
			        class TestClass {
			          /**
			           * @returns A map.
			           */
			          constructor() {
			            return new Map();
			          }
			        }
			        ",
            None,
            None,
        ),
        (
            "
			        class TestClass {
			          /**
			           *
			           */
			          constructor() { }
			        }
			        ",
            Some(serde_json::json!([
              {
                "checkConstructors": false,
              },
            ])),
            None,
        ),
        (
            "
			      class TestClass {
			        /**
			         *
			         */
			        get Test() { }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			      class TestClass {
			        /**
			         * @returns A number.
			         */
			        get Test() {
			          return 0;
			        }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			      class TestClass {
			        /**
			         * pass(getter but config.checkGetters is false)
			         */
			        get Test() {
			          return 0;
			        }
			      }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": false,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              resolve();
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              setTimeout(() => {
			                resolve();
			              });
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              foo();
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              abc((resolve) => {
			                resolve(true);
			              });
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              abc(function (resolve) {
			                resolve(true);
			              });
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (true) {
			                resolve();
			              }
			            });
			            return;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise();
			          }
			      ",
            None,
            None,
        ),
        (
            "
			        /**
			         * Description.
			         */
			        async function foo() {
			          return new Promise(resolve => resolve());
			        }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       *
			       * @returns {void}.
			       */
			      export function readFixture(path: string): void;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       */
			      export function readFixture(path: string): void;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       */
			      export function readFixture(path: string);
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * @param ms time in millis
			       */
			      export const sleep = (ms: number) =>
			        new Promise<void>((res) => setTimeout(res, ms));
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * @param ms time in millis
			       */
			      export const sleep = (ms: number) => {
			        return new Promise<void>((res) => setTimeout(res, ms));
			      };
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * @param ms time in millis
			       */
			      export const sleep = (ms: number) =>
			        (new Promise<void>((res) => setTimeout(res, ms)));
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): asserts val is string;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): asserts val;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export function quux(val: unknown): asserts val is string;
			      export function quux(val: unknown) {}
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): Promise<void>;
			      ",
            None,
            None,
        ),
        (
            "
			          /**
                       * Has single quote ' in comment.
			           * @returns Foo.
			           */
			          function quux () {
			            return foo;
			          }
			      ",
            None,
            None,
        ),
        // Cases added from eslint-plugin-jsdoc v65.0.1 `test/rules/assertions/requireReturns.js`.
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @returns Foo.
        //    */
        //   function quux () {
        //
        //     return foo;
        //   }
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    *
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @async
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @function
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceReturnsWithAsync":true}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @callback
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceReturnsWithAsync":true}])),
        //     None,
        // ),
        (
            r"
      class TestClass {
        /**
         *
         */
        get Test() {
          return 0;
        }
      }
      ",
            Some(serde_json::json!([{"checkGetters":false}])),
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /** Enumerates possible genders for a product's target demographic. */
        //       enum Gender {
        // Unisex,
        // Mens,
        // Women
        //       }
        //
        //       export default Gender;
        //       ",
        //     Some(serde_json::json!([{"contexts":[":not(:matches(VariableDeclarator))"]}])),
        //     None,
        // ),
        // Disabled: enable with https://github.com/oxc-project/oxc/pull/30848.
        // (
        //     r"
        // /**
        //  * @param ms time in millis
        //  */
        // export const sleep = (ms: number) =>
        //   new Promise<void>((res) => setTimeout(res, ms));
        //       ",
        //     None,
        //     None,
        // ),
        // Disabled: enable with https://github.com/oxc-project/oxc/pull/30848.
        // (
        //     r"
        // /**
        //  * @param ms time in millis
        //  */
        // export const sleep = (ms: number) => {
        //   return new Promise<void>((res) => setTimeout(res, ms));
        // };
        //       ",
        //     None,
        //     None,
        // ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @returns The file contents as buffer.
       */
      export function readFixture(path: string): Promise<Buffer>;
      ",
            None,
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // function quux () {}
        //
        // class Test {
        //   /**
        //    * @returns {string} The test value
        //    */
        //   abstract Test(): string;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["FunctionDeclaration",{"context":"TSEmptyBodyFunctionExpression","forceRequireReturn":true}]}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // function quux (foo) {
        //
        //   return foo;
        // }
        //       ",
        //     Some(serde_json::json!([{"publicOnly":true}])),
        //     None,
        // ),
    ];

    let fail = vec![
        (
            "
			          /**
			           * fail(no @returns)
			           */
			          function quux (foo) {

			            return foo;
			          }
			      ",
            None,
            None,
        ),
        (
            "
                      /**
                       * @callback Getter
                       * @returns {number} callback return
                       */

                      /**
                       * Function doc missing returns.
                       */
                      function quux () {
                        return 1;
                      }",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {
			            someLabel: {
			              return foo;
			            }
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const foo = () => ({
			            bar: 'baz'
			          })
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const foo = bar=>({ bar })
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const foo = bar => bar.baz()
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return foo;
			          }
			      ",
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "returns": "return",
          },
        },
      } })),
        ),
        (
            "
			          /**
			           * fail(forceRequireReturn: true)
			           */
			          async function quux() {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          const quux = async function () {}
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * fail(forceRequireReturn: true)
			           */
			          const quux = async () => {}
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			           /**
			            * fail(forceRequireReturn: true)
			            */
			           async function quux () {}
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			      const language = {
			        /**
			         * @param {string} name
			         */
			        get name() {
			          return this._name;
			        }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * fail(forceReturnsWithAsync: true)
			           */
			          async function quux () {
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @returns {undefined}
			           * @returns {void}
			           */
			          function quux (foo) {

			            return foo;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param foo
			           */
			          function quux (foo) {
			            return 'bar';
			          }
			      ",
            Some(serde_json::json!([
              {
                "exemptedBy": [
                  "notPresent",
                ],
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * @param {array} a
			       */
			      async function foo(a) {
			        return;
			      }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * @param {array} a
			       */
			      async function foo(a) {
			        return Promise.all(a);
			      }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			      class foo {
			        /** gets bar */
			        get bar() {
			          return 0;
			        }
			      }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": true,
              },
            ])),
            None,
        ),
        (
            "
			        class TestClass {
			          /**
			           *
			           */
			          constructor() {
			            return new Map();
			          }
			        }
			        ",
            Some(serde_json::json!([
              {
                "checkConstructors": true,
              },
            ])),
            None,
        ),
        (
            "
			      class TestClass {
			        /**
			         *
			         */
			        get Test() {
			          return 0;
			        }
			      }
			      ",
            Some(serde_json::json!([
              {
                "checkGetters": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              resolve(foo);
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              setTimeout(() => {
			                resolve(true);
			              });
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			            return new Promise(function (resolve, reject) {
			              foo(resolve);
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              while(true) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              do {
			                resolve(true);
			              }
			              while(true)
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (true) {
			                resolve(true);
			              }
			              return;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (resolve(true)) {
			                return;
			              }
			              return;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (true) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              true ? resolve(true) : null;
			              return;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            var a = {};
			            return new Promise((resolve, reject) => {
			              with (a) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            var a = {};
			            return new Promise((resolve, reject) => {
			              try {
			                resolve(true);
			              } catch (err) {}
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            var a = {};
			            return new Promise((resolve, reject) => {
			              try {
			              } catch (err) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            var a = {};
			            return new Promise((resolve, reject) => {
			              try {
			              } catch (err) {
			              } finally {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            var a = {};
			            return new Promise((resolve, reject) => {
			              switch (a) {
			              case 'abc':
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (true) {
			                resolve();
			              } else {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              for (let i = 0; i < 5 ; i++) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              for (const i of obj) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              for (const i in obj) {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              if (true) {
			                return;
			              } else {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              function a () {
			                resolve(true);
			              }
			              a();
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              return () => {
			                identifierForCoverage;
			                resolve(true);
			              };
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              a || resolve(true);
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              (r = resolve(true));
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              a + (resolve(true));
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              a, resolve(true);
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              +resolve();
			              [...resolve()];
			              [...+resolve(true)];
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise(function * (resolve, reject) {
			              yield resolve(true)
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise(async function (resolve, reject) {
			              await resolve(true)
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              someLabel: {
			                resolve(true);
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              var obj = {
			                [someKey]: 'val',
			                anotherKey: resolve(true)
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              var obj = {
			                [resolve(true)]: 'val',
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              `abc${resolve(true)}`;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              tagTemp`abc${resolve(true)}`;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              a.b[resolve(true)].c;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              abc?.[resolve(true)].d?.e(resolve(true));
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              const [a = resolve(true)] = arr;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              const {a = resolve(true)} = obj;
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              import(resolve(true));
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              class A {
			                method1 () {
			                  resolve();
			                }
			                @dec(function () {
			                  resolve()
			                })
			                method2 () {
			                  resolve(true);
			                }
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              class A {
			                method1 () {
			                  resolve();
			                }
			                @dec(function () {
			                  resolve(true)
			                })
			                method2 () {}
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              const a = class {
			                [b] () {
			                  resolve();
			                }
			                method1 () {
			                  resolve(true);
			                }
			                method2 () {}
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise((resolve, reject) => {
			              const a = class {
			                [b] () {
			                  resolve(true);
			                }
			              }
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          export function quux () {
			            return new Promise((resolve, reject) => {
			              resolve(true);
			            });
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux () {
			            return new Promise();
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          async function quux () {
			            return new Promise();
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          async function quux () {
			            return new Promise((resolve, reject) => {});
			          }
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       */
			      export function readFixture(path: string): void;
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       */
			      export function readFixture(path: string);
			      ",
            Some(serde_json::json!([
              {
                "forceRequireReturn": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * Reads a test fixture.
			       */
			      export function readFixture(path: string): Promise<Buffer>;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): val is string;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): Promise<void>;
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): Observable<void>;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Does it.
			       * @param val The value.
			       */
			      export declare function quux(val: unknown): Lib.Promise<void>;
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * @param ms time in millis
			       */
			      export const sleep = (ms: number) =>
			        new Promise<void>((res) => setTimeout(res, ms));
			      ",
            Some(serde_json::json!([
              {
                "forceReturnsWithAsync": true,
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * @param {array} a
			       */
			      async function foo(a) {
			        return Promise.all(a);
			      }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Description.
			       */
			      export default async function demo() {
			        return true;
			      }
			      ",
            None,
            None,
        ),
        // Cases added from eslint-plugin-jsdoc v65.0.1 `test/rules/assertions/requireReturns.js`.
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return foo;
          }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         *
         */
        function quux (foo) {

          return foo;
        }
      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          async function quux() {
          }
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          const quux = async () => {}
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
           /**
            *
            */
           async function quux () {}
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    *
        //    */
        //   function quux () {
        //   }
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceRequireReturn":true}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @function
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceRequireReturn":true}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @callback
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceRequireReturn":true}])),
        //     None,
        // ),
        (
            r"
          /**
           *
           */
          async function quux () {
          }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @function
        //    * @async
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceReturnsWithAsync":true}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @callback
        //    * @async
        //    */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceReturnsWithAsync":true}])),
        //     None,
        // ),
        // Disabled: blocked tags (`tagNamePreference` set to `false`) are reported by `check-tag-names` only.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @returns
        //    */
        //   function quux () {
        //
        //   }
        //       ",
        //     None,
        //     Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"returns":false}}}})),
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       class quux {
        // /**
        //  *
        //  */
        // quux () {
        // }
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"],"forceRequireReturn":true}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r#"
        // export class A {
        //   /**
        //    * Description.
        //    */
        //   public f(): string {
        //     return "";
        //   }
        // }
        //
        // export interface B {
        //   /**
        //    * Description.
        //    */
        //   f(): string;
        //
        //   /**
        //    * Description.
        //    */
        //   g: () => string;
        //
        //   /**
        //    * Description.
        //    */
        //   h(): void;
        //
        //   /**
        //    * Description.
        //    */
        //   i: () => void;
        // }
        //
        // /**
        //  * Description.
        //  */
        // export function f(): string {
        //   return "";
        // }
        //       "#,
        //     Some(serde_json::json!([{"contexts":[":not(BlockStatement) > FunctionDeclaration","MethodDefinition","TSMethodSignature","TSPropertySignature > TSTypeAnnotation > TSFunctionType"]}])),
        //     None,
        // ),
        (
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) =>
          new Promise<string>((res) => setTimeout(res, ms));
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) => {
          return new Promise<string>((res) => setTimeout(res, ms));
        };
      ",
            None,
            None,
        ),
        // Disabled: enable with https://github.com/oxc-project/oxc/pull/30848.
        // (
        //     r"
        //       /**
        //        * Reads a test fixture.
        //        */
        //       export function readFixture(path: string): Promise<Buffer>;
        //       ",
        //     None,
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // function quux () {}
        //
        // class Test {
        //   /**
        //    *
        //    */
        //   abstract Test(): string;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["FunctionDeclaration",{"context":"TSEmptyBodyFunctionExpression","forceRequireReturn":true}]}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // module.exports = function quux (foo) {
        //
        //   return foo;
        // }
        //       ",
        //     Some(serde_json::json!([{"publicOnly":true}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // const a = function quux (foo) {
        //
        //   return foo;
        // };
        //
        // export default a;
        //       ",
        //     Some(serde_json::json!([{"publicOnly":true}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // export default function quux (foo) {
        //
        //   return foo;
        // };
        //       ",
        //     Some(serde_json::json!([{"publicOnly":{"ancestorsOnly":true,"esm":true}}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // exports.quux = function quux (foo) {
        //
        //   return foo;
        // };
        //       ",
        //     Some(serde_json::json!([{"publicOnly":{"cjs":true}}])),
        //     None,
        // ),
        // Disabled: `publicOnly` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // window.quux = function quux (foo) {
        //
        //   return foo;
        // };
        //       ",
        //     Some(serde_json::json!([{"publicOnly":{"window":true}}])),
        //     None,
        // ),
    ];

    // eslint-plugin-jsdoc v65.0.1 invalid cases with their `output`, or unchanged code when there is none.
    let fix = vec![
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return foo;
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

            return foo;
          }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         *
         */
        function quux (foo) {

          return foo;
        }
      ",
            r"
        /**
         *
         * @returns
         */
        function quux (foo) {

          return foo;
        }
      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {
            someLabel: {
              return foo;
            }
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {
            someLabel: {
              return foo;
            }
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          const foo = () => ({
            bar: 'baz'
          })
      ",
            r"
          /**
           *
           */
          const foo = () => ({
            bar: 'baz'
          })
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          const foo = bar=>({ bar })
      ",
            r"
          /**
           *
           */
          const foo = bar=>({ bar })
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          const foo = bar => bar.baz()
      ",
            r"
          /**
           *
           */
          const foo = bar => bar.baz()
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return foo;
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

            return foo;
          }
      ",
            None,
            Some(
                serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"returns":"return"}}}}),
            ),
        ),
        (
            r"
          /**
           *
           */
          async function quux() {
          }
      ",
            r"
          /**
           *
           */
          async function quux() {
          }
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          const quux = async function () {}
      ",
            r"
          /**
           *
           */
          const quux = async function () {}
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          const quux = async () => {}
      ",
            r"
          /**
           *
           */
          const quux = async () => {}
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
           /**
            *
            */
           async function quux () {}
      ",
            r"
           /**
            *
            */
           async function quux () {}
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
          }
      ",
            r"
          /**
           *
           */
          function quux () {
          }
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
      const language = {
        /**
         * @param {string} name
         */
        get name() {
          return this._name;
        }
      }
      ",
            r"
      const language = {
        /**
         * @param {string} name
         */
        get name() {
          return this._name;
        }
      }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          async function quux () {
          }
      ",
            r"
          /**
           *
           */
          async function quux () {
          }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
          /**
           * @returns {undefined}
           * @returns {void}
           */
          function quux (foo) {

            return foo;
          }
      ",
            r"
          /**
           * @returns {undefined}
           * @returns {void}
           */
          function quux (foo) {

            return foo;
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param foo
           */
          function quux (foo) {
            return 'bar';
          }
      ",
            r"
          /**
           * @param foo
           */
          function quux (foo) {
            return 'bar';
          }
      ",
            Some(serde_json::json!([{"exemptedBy":["notPresent"]}])),
            None,
        ),
        (
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return;
      }
      ",
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return;
      }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return Promise.all(a);
      }
      ",
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return Promise.all(a);
      }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
      class foo {
        /** gets bar */
        get bar() {
          return 0;
        }
      }
      ",
            r"
      class foo {
        /** gets bar */
        get bar() {
          return 0;
        }
      }
      ",
            Some(serde_json::json!([{"checkGetters":true}])),
            None,
        ),
        (
            r"
        class TestClass {
          /**
           *
           */
          constructor() {
            return new Map();
          }
        }
        ",
            r"
        class TestClass {
          /**
           *
           */
          constructor() {
            return new Map();
          }
        }
        ",
            Some(serde_json::json!([{"checkConstructors":true}])),
            None,
        ),
        (
            r"
      class TestClass {
        /**
         *
         */
        get Test() {
          return 0;
        }
      }
      ",
            r"
      class TestClass {
        /**
         *
         */
        get Test() {
          return 0;
        }
      }
      ",
            Some(serde_json::json!([{"checkGetters":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              resolve(foo);
            });
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              resolve(foo);
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              setTimeout(() => {
                resolve(true);
              });
            });
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              setTimeout(() => {
                resolve(true);
              });
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              foo(resolve);
            });
          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

            return new Promise(function (resolve, reject) {
              foo(resolve);
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              while(true) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              while(true) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              do {
                resolve(true);
              }
              while(true)
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              do {
                resolve(true);
              }
              while(true)
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve(true);
              }
              return;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve(true);
              }
              return;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (resolve(true)) {
                return;
              }
              return;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (resolve(true)) {
                return;
              }
              return;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              true ? resolve(true) : null;
              return;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              true ? resolve(true) : null;
              return;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              with (a) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              with (a) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
                resolve(true);
              } catch (err) {}
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
                resolve(true);
              } catch (err) {}
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
              } catch (err) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
              } catch (err) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
              } catch (err) {
              } finally {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              try {
              } catch (err) {
              } finally {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              switch (a) {
              case 'abc':
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            var a = {};
            return new Promise((resolve, reject) => {
              switch (a) {
              case 'abc':
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve();
              } else {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                resolve();
              } else {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (let i = 0; i < 5 ; i++) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (let i = 0; i < 5 ; i++) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (const i of obj) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (const i of obj) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (const i in obj) {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              for (const i in obj) {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                return;
              } else {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              if (true) {
                return;
              } else {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              function a () {
                resolve(true);
              }
              a();
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              function a () {
                resolve(true);
              }
              a();
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              return () => {
                identifierForCoverage;
                resolve(true);
              };
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              return () => {
                identifierForCoverage;
                resolve(true);
              };
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a || resolve(true);
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a || resolve(true);
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              (r = resolve(true));
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              (r = resolve(true));
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a + (resolve(true));
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a + (resolve(true));
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a, resolve(true);
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a, resolve(true);
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              +resolve();
              [...resolve()];
              [...+resolve(true)];
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              +resolve();
              [...resolve()];
              [...+resolve(true)];
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise(function * (resolve, reject) {
              yield resolve(true)
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise(function * (resolve, reject) {
              yield resolve(true)
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise(async function (resolve, reject) {
              await resolve(true)
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise(async function (resolve, reject) {
              await resolve(true)
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              someLabel: {
                resolve(true);
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              someLabel: {
                resolve(true);
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              var obj = {
                [someKey]: 'val',
                anotherKey: resolve(true)
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              var obj = {
                [someKey]: 'val',
                anotherKey: resolve(true)
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              var obj = {
                [resolve(true)]: 'val',
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              var obj = {
                [resolve(true)]: 'val',
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              `abc${resolve(true)}`;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              `abc${resolve(true)}`;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              tagTemp`abc${resolve(true)}`;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              tagTemp`abc${resolve(true)}`;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a.b[resolve(true)].c;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              a.b[resolve(true)].c;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              abc?.[resolve(true)].d?.e(resolve(true));
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              abc?.[resolve(true)].d?.e(resolve(true));
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const [a = resolve(true)] = arr;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const [a = resolve(true)] = arr;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const {a = resolve(true)} = obj;
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const {a = resolve(true)} = obj;
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              import(resolve(true));
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              import(resolve(true));
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              class A {
                method1 () {
                  resolve();
                }
                @dec(function () {
                  resolve()
                })
                method2 () {
                  resolve(true);
                }
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              class A {
                method1 () {
                  resolve();
                }
                @dec(function () {
                  resolve()
                })
                method2 () {
                  resolve(true);
                }
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              class A {
                method1 () {
                  resolve();
                }
                @dec(function () {
                  resolve(true)
                })
                method2 () {}
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              class A {
                method1 () {
                  resolve();
                }
                @dec(function () {
                  resolve(true)
                })
                method2 () {}
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const a = class {
                [b] () {
                  resolve();
                }
                method1 () {
                  resolve(true);
                }
                method2 () {}
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const a = class {
                [b] () {
                  resolve();
                }
                method1 () {
                  resolve(true);
                }
                method2 () {}
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const a = class {
                [b] () {
                  resolve(true);
                }
              }
            });
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise((resolve, reject) => {
              const a = class {
                [b] () {
                  resolve(true);
                }
              }
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          export function quux () {
            return new Promise((resolve, reject) => {
              resolve(true);
            });
          }
      ",
            r"
          /**
           *
           */
          export function quux () {
            return new Promise((resolve, reject) => {
              resolve(true);
            });
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return new Promise();
          }
      ",
            r"
          /**
           *
           */
          function quux () {
            return new Promise();
          }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          async function quux () {
            return new Promise();
          }
      ",
            r"
          /**
           *
           */
          async function quux () {
            return new Promise();
          }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          async function quux () {
            return new Promise((resolve, reject) => {});
          }
      ",
            r"
          /**
           *
           */
          async function quux () {
            return new Promise((resolve, reject) => {});
          }
      ",
            Some(serde_json::json!([{"forceReturnsWithAsync":true}])),
            None,
        ),
        (
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) =>
          new Promise<string>((res) => setTimeout(res, ms));
      ",
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) =>
          new Promise<string>((res) => setTimeout(res, ms));
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) => {
          return new Promise<string>((res) => setTimeout(res, ms));
        };
      ",
            r"
        /**
         * @param ms time in millis
         */
        export const sleep = (ms: number) => {
          return new Promise<string>((res) => setTimeout(res, ms));
        };
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       */
      export function readFixture(path: string): void;
      ",
            r"
      /**
       * Reads a test fixture.
       */
      export function readFixture(path: string): void;
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       */
      export function readFixture(path: string);
      ",
            r"
      /**
       * Reads a test fixture.
       */
      export function readFixture(path: string);
      ",
            Some(serde_json::json!([{"forceRequireReturn":true}])),
            None,
        ),
        (
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return Promise.all(a);
      }
      ",
            r"
      /**
       * @param {array} a
       */
      async function foo(a) {
        return Promise.all(a);
      }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Description.
       */
      export default async function demo() {
        return true;
      }
      ",
            r"
      /**
       * Description.
       */
      export default async function demo() {
        return true;
      }
      ",
            None,
            None,
        ),
    ];

    Tester::new(RequireReturns::NAME, RequireReturns::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
