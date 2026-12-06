use oxc_ast::{
    AstKind,
    ast::{
        Argument, ArrayAssignmentTargetElement, ArrayExpressionElement, ArrayPatternElement,
        AssignmentTarget, AssignmentTargetMaybeDefault, AssignmentTargetProperty, BindingPattern,
        ChainElement, Expression, Function, FunctionType, MemberExpression, MethodDefinitionKind,
        ObjectPropertyKind, PropertyKey, Statement, TemplateLiteral, VariableDeclarator,
        YieldExpression,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, JSDocTag};
use oxc_span::Span;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

fn duplicate_tag_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Found more than one @{tag_name} declaration."))
        .with_help(format!("Remove the redundant `@{tag_name}` tags."))
        .with_label(span)
}

fn missing_yield_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but yield expression not available in function."
    ))
    .with_help(format!("Add a `yield` expression with a value, or remove the `@{tag_name}` tag."))
    .with_label(span)
}

fn never_yield_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but yield expression is present in function."
    ))
    .with_help(format!("Remove the `yield` expressions, or change the `@{tag_name}` type."))
    .with_label(span)
}

fn missing_yield_return_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but yield expression with return value not available in function."
    ))
    .with_help(format!(
        "Use the value of a `yield` expression (e.g. `const value = yield;`), or remove the `@{tag_name}` tag."
    ))
    .with_label(span)
}

fn never_yield_return_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but yield expression with return value is present in function."
    ))
    .with_help(format!(
        "Stop using the value of `yield` expressions, or change the `@{tag_name}` type."
    ))
    .with_label(span)
}

fn blocked_tag_diagnostic(message: String, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message)
        .with_help("Remove the tag, or allow it in `settings.jsdoc.tagNamePreference`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireYieldsCheck(Box<RequireYieldsCheckConfig>);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireYieldsCheckConfig {
    /// Avoids checking the function body and merely insists that all generators have `@yields`.
    /// Non-generator functions with a `@yields` tag (or a `@next` tag, with the `next` option)
    /// are always reported.
    check_generators_only: bool,
    /// Accepted for compatibility with eslint-plugin-jsdoc, where this option of the rule
    /// has no effect either. Functions are always checked.
    contexts: Vec<YieldsCheckContext>,
    /// If `true`, also requires that a (non-standard) `@next` tag is matched by a `yield`
    /// expression whose value is used, as in `const value = yield;`.
    next: bool,
}

// Only parsed, to accept the same configuration as eslint-plugin-jsdoc.
#[expect(dead_code)]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum YieldsCheckContext {
    Selector(String),
    Object(YieldsCheckContextObject),
}

#[expect(dead_code)]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct YieldsCheckContextObject {
    #[serde(default)]
    comment: Option<String>,
    #[serde(default)]
    context: Option<String>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Ensures that if a `@yields` tag is present, the function body contains a `yield`
    /// expression with a value. With the `next` option, also ensures that a `@next` tag is
    /// matched by a `yield` expression whose value is used.
    ///
    /// Functions are skipped when their JSDoc has an `@abstract`, `@virtual`, `@class`,
    /// `@constructor` or `@interface` tag, when they are class constructors, and when the
    /// enclosing class has an `@interface` tag. A type of `undefined`, `void`, `*`, `any`,
    /// or a union with `undefined` or `void` does not require a `yield` value.
    ///
    /// ### Why is this bad?
    ///
    /// A `@yields` tag on a function that never yields a value is misleading
    /// documentation, usually left behind after a refactor.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @yields {string}
    ///  */
    /// function * quux () {}
    ///
    /// /**
    ///  * @yields {never}
    ///  */
    /// function * quux () {
    ///   yield 5;
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @yields {string}
    ///  */
    /// function * quux () {
    ///   yield 'foo';
    /// }
    ///
    /// /**
    ///  * @yields {void}
    ///  */
    /// function * quux () {}
    /// ```
    RequireYieldsCheck,
    jsdoc,
    pedantic,
    recommended,
    config = RequireYieldsCheckConfig,
    version = "next",
    short_description = "Requires a `yield` expression with a value when `@yields` is documented.",
);

impl Rule for RequireYieldsCheck {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let func = match node.kind() {
            // Overload signatures and abstract methods are not checked, as
            // eslint-plugin-jsdoc does not visit `TSEmptyBodyFunctionExpression`.
            AstKind::Function(func)
                if func.r#type == FunctionType::TSEmptyBodyFunctionExpression =>
            {
                return;
            }
            AstKind::Function(func) => Some(func),
            AstKind::ArrowFunctionExpression(_) => None,
            _ => return,
        };

        // Like eslint-plugin-jsdoc, only the JSDoc block closest to the function is checked.
        let Some(jsdoc) = get_function_nearest_jsdoc_node(node, ctx)
            .and_then(|node| ctx.jsdoc().get_all_by_node(ctx.nodes(), node))
            .and_then(|jsdocs| jsdocs.iter().last())
        else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        if should_ignore_as_private(jsdoc, settings)
            || should_ignore_as_internal(jsdoc, settings)
            || can_skip(jsdoc, node, ctx)
        {
            return;
        }

        // Report the whole JSDoc block, including `/**` and `*/`.
        let block_span = jsdoc.span.expand_left(3).expand_right(2);
        let is_generator = func.is_some_and(|func| func.generator);
        let check_generators_only = self.0.check_generators_only;

        // `@yields` needs a `yield` with a value; `@next` needs a `yield` whose value is used.
        for (tag_name, check_return_value) in [("yields", false), ("next", true)] {
            if check_return_value && !self.0.next {
                continue;
            }
            let Some((tag_name, tag)) = find_single_tag(jsdoc, tag_name, block_span, ctx) else {
                continue;
            };

            let has_value = || has_yield_value(func, check_return_value);
            if is_never_type(tag) {
                if has_value() {
                    ctx.diagnostic(if check_return_value {
                        never_yield_return_diagnostic(tag_name, block_span)
                    } else {
                        never_yield_diagnostic(tag_name, block_span)
                    });
                }
            } else if (check_generators_only && !is_generator)
                || !(may_be_undefined_type(tag) || has_value())
            {
                ctx.diagnostic(if check_return_value {
                    missing_yield_return_diagnostic(tag_name, block_span)
                } else {
                    missing_yield_diagnostic(tag_name, block_span)
                });
            }
        }
    }
}

/// Tags whose functions are not expected to yield anything.
const SKIP_TAG_NAMES: [&str; 5] = ["abstract", "virtual", "class", "constructor", "interface"];

fn has_tag_ignore_case(jsdoc: &JSDoc, tag_name: &str) -> bool {
    jsdoc.tags().iter().any(|tag| tag.kind.parsed().eq_ignore_ascii_case(tag_name))
}

fn can_skip<'a>(jsdoc: &JSDoc<'a>, node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    if SKIP_TAG_NAMES.iter().any(|name| has_tag_ignore_case(jsdoc, name)) {
        return true;
    }

    // Class constructors do not yield.
    if let AstKind::MethodDefinition(method) = ctx.nodes().parent_kind(node.id())
        && method.kind == MethodDefinitionKind::Constructor
    {
        return true;
    }

    // Methods of an `@interface` class are declarations only.
    let Some(class_node) =
        ctx.nodes().ancestors(node.id()).find(|node| matches!(node.kind(), AstKind::Class(_)))
    else {
        return false;
    };
    let class_doc_node = match ctx.nodes().parent_kind(class_node.id()) {
        AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_) => {
            ctx.nodes().parent_node(class_node.id())
        }
        _ => class_node,
    };
    ctx.jsdoc()
        .get_all_by_node(ctx.nodes(), class_doc_node)
        .and_then(|jsdocs| jsdocs.iter().last())
        .is_some_and(|class_doc| has_tag_ignore_case(class_doc, "interface"))
}

/// Finds the only tag for the preferred name of `tag_name`.
///
/// Reports and returns `None` if the tag is blocked by `settings.jsdoc.tagNamePreference`
/// or appears more than once.
fn find_single_tag<'a, 'b>(
    jsdoc: &'b JSDoc<'a>,
    tag_name: &'static str,
    block_span: Span,
    ctx: &LintContext<'a>,
) -> Option<(&'b str, &'b JSDocTag<'a>)>
where
    'a: 'b,
{
    let settings = &ctx.settings().jsdoc;
    if let Some(message) = settings.check_blocked_tag_name(tag_name) {
        if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == tag_name) {
            // Match the eslint-plugin-jsdoc default message, which has no trailing period.
            let default_message = format!("Unexpected tag `@{tag_name}`");
            let message = if message.strip_suffix('.') == Some(default_message.as_str()) {
                default_message
            } else {
                message.into_owned()
            };
            ctx.diagnostic(blocked_tag_diagnostic(message, tag.kind.span));
        }
        return None;
    }

    let preferred_tag_name = settings.resolve_tag_name(tag_name);
    let mut tags = jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == preferred_tag_name);
    let tag = tags.next()?;
    if tags.next().is_some() {
        ctx.diagnostic(duplicate_tag_diagnostic(preferred_tag_name, block_span));
        return None;
    }

    Some((tag.kind.parsed(), tag))
}

fn tag_type<'a>(tag: &JSDocTag<'a>) -> &'a str {
    tag.type_comment().0.map_or("", |ty| ty.parsed().trim())
}

fn is_never_type(tag: &JSDocTag) -> bool {
    tag_type(tag) == "never"
}

/// Port of `mayBeUndefinedTypeTag` from eslint-plugin-jsdoc.
///
/// Only a top-level union is inspected, so `Promise<void>` still requires a value.
fn may_be_undefined_type(tag: &JSDocTag) -> bool {
    let ty = tag_type(tag);
    if matches!(ty, "undefined" | "void" | "*" | "any") {
        return true;
    }

    let mut members = vec![];
    let mut depth = 0usize;
    let mut quote = None;
    let mut start = 0;
    let mut prev = '\0';
    for (i, c) in ty.char_indices() {
        if let Some(q) = quote {
            if c == q && prev != '\\' {
                quote = None;
            }
        } else {
            match c {
                '"' | '\'' | '`' => quote = Some(c),
                '(' | '[' | '{' | '<' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                // `=>` is a function type, not the end of a generic
                '>' if prev != '=' => depth = depth.saturating_sub(1),
                // A top-level function type such as `() => void | undefined` is not a union.
                '>' if depth == 0 => return false,
                '|' if depth == 0 => {
                    members.push(&ty[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        prev = c;
    }
    members.push(&ty[start..]);

    members.len() > 1 && members.iter().any(|member| matches!(member.trim(), "undefined" | "void"))
}

/// Port of `hasYieldValue` from eslint-plugin-jsdoc.
///
/// With `check_return_value`, only a `yield` whose value initializes a variable
/// (e.g. `const value = yield;`) counts. Otherwise, any `yield` with an argument counts.
fn has_yield_value(func: Option<&Function>, check_return_value: bool) -> bool {
    let Some(func) = func else { return false };
    if !func.generator {
        return false;
    }
    let Some(body) = &func.body else { return false };

    let finder = YieldFinder { check_return_value };
    body.statements.iter().any(|stmt| finder.statement(stmt))
}

/// Port of `hasNonFunctionYield` from eslint-plugin-jsdoc.
///
/// This visits the same nodes as eslint-plugin-jsdoc, so a `yield` under other nodes (for
/// example `await`, `new`, `throw` or a loop condition) is not found.
/// Nested functions and classes are not visited.
struct YieldFinder {
    check_return_value: bool,
}

impl YieldFinder {
    fn statement(&self, stmt: &Statement) -> bool {
        match stmt {
            Statement::BlockStatement(block) => self.statements(&block.body),
            Statement::ExpressionStatement(stmt) => self.expression(&stmt.expression),
            Statement::IfStatement(stmt) => {
                self.expression(&stmt.test)
                    || self.statement(&stmt.consequent)
                    || stmt.alternate.as_ref().is_some_and(|alt| self.statement(alt))
            }
            Statement::DoWhileStatement(stmt) => self.statement(&stmt.body),
            Statement::ForInStatement(stmt) => self.statement(&stmt.body),
            Statement::ForOfStatement(stmt) => self.statement(&stmt.body),
            Statement::ForStatement(stmt) => self.statement(&stmt.body),
            Statement::LabeledStatement(stmt) => self.statement(&stmt.body),
            Statement::WhileStatement(stmt) => self.statement(&stmt.body),
            Statement::WithStatement(stmt) => self.statement(&stmt.body),
            Statement::ReturnStatement(stmt) => {
                stmt.argument.as_ref().is_some_and(|arg| self.expression(arg))
            }
            Statement::SwitchStatement(stmt) => {
                stmt.cases.iter().any(|case| self.statements(&case.consequent))
            }
            Statement::TryStatement(stmt) => {
                self.statements(&stmt.block.body)
                    || stmt
                        .handler
                        .as_ref()
                        .is_some_and(|handler| self.statements(&handler.body.body))
                    || stmt.finalizer.as_ref().is_some_and(|block| self.statements(&block.body))
            }
            Statement::VariableDeclaration(decl) => {
                decl.declarations.iter().any(|decl| self.variable_declarator(decl))
            }
            _ => false,
        }
    }

    fn statements(&self, stmts: &[Statement]) -> bool {
        stmts.iter().any(|stmt| self.statement(stmt))
    }

    fn variable_declarator(&self, decl: &VariableDeclarator) -> bool {
        if self.binding_pattern(&decl.id) {
            return true;
        }
        let Some(init) = &decl.init else { return false };
        // A `yield` directly initializing a variable is the only one whose value counts as used.
        if let Expression::YieldExpression(yield_expr) = init.without_parentheses() {
            return self.yield_expression(yield_expr, true);
        }
        self.expression(init)
    }

    fn yield_expression(&self, yield_expr: &YieldExpression, parent_is_declarator: bool) -> bool {
        if self.check_return_value { parent_is_declarator } else { yield_expr.argument.is_some() }
    }

    fn expression(&self, expr: &Expression) -> bool {
        match expr {
            Expression::ParenthesizedExpression(expr) => self.expression(&expr.expression),
            Expression::YieldExpression(yield_expr) => self.yield_expression(yield_expr, false),
            Expression::ArrayExpression(array) => {
                array.elements.iter().any(|element| match element {
                    ArrayExpressionElement::SpreadElement(spread) => {
                        self.expression(&spread.argument)
                    }
                    ArrayExpressionElement::Elision(_) => false,
                    _ => self.expression(element.to_expression()),
                })
            }
            Expression::AssignmentExpression(assign) => {
                self.assignment_target(&assign.left) || self.expression(&assign.right)
            }
            Expression::BinaryExpression(binary) => {
                self.expression(&binary.left) || self.expression(&binary.right)
            }
            Expression::LogicalExpression(logical) => {
                self.expression(&logical.left) || self.expression(&logical.right)
            }
            // `#x in obj` is a `BinaryExpression` in ESTree.
            Expression::PrivateInExpression(expr) => self.expression(&expr.right),
            Expression::CallExpression(call) => self.arguments(&call.arguments),
            Expression::ChainExpression(chain) => match &chain.expression {
                ChainElement::CallExpression(call) => self.arguments(&call.arguments),
                ChainElement::TSNonNullExpression(_) => false,
                element => element.as_member_expression().is_some_and(|member| self.member(member)),
            },
            Expression::ConditionalExpression(cond) => {
                self.expression(&cond.test)
                    || self.expression(&cond.consequent)
                    || self.expression(&cond.alternate)
            }
            Expression::ImportExpression(import) => self.expression(&import.source),
            Expression::ObjectExpression(object) => {
                object.properties.iter().any(|property| match property {
                    ObjectPropertyKind::ObjectProperty(property) => {
                        self.property_key(&property.key) || self.expression(&property.value)
                    }
                    // A method is a `Property` whose value is a function, so only its key counts.
                    ObjectPropertyKind::MethodProperty(method) => self.property_key(&method.key),
                    ObjectPropertyKind::SpreadProperty(spread) => self.expression(&spread.argument),
                })
            }
            Expression::SequenceExpression(seq) => {
                seq.expressions.iter().any(|expr| self.expression(expr))
            }
            Expression::TemplateLiteral(template) => self.template_literal(template),
            Expression::TaggedTemplateExpression(tagged) => self.template_literal(&tagged.quasi),
            Expression::UnaryExpression(unary) => self.expression(&unary.argument),
            _ => expr.as_member_expression().is_some_and(|member| self.member(member)),
        }
    }

    fn arguments(&self, arguments: &[Argument]) -> bool {
        arguments.iter().any(|argument| match argument {
            Argument::SpreadElement(spread) => self.expression(&spread.argument),
            _ => self.expression(argument.to_expression()),
        })
    }

    fn member(&self, member: &MemberExpression) -> bool {
        match member {
            MemberExpression::ComputedMemberExpression(member) => {
                self.expression(&member.object) || self.expression(&member.expression)
            }
            MemberExpression::StaticMemberExpression(member) => self.expression(&member.object),
            MemberExpression::PrivateFieldExpression(member) => self.expression(&member.object),
        }
    }

    fn template_literal(&self, template: &TemplateLiteral) -> bool {
        template.expressions.iter().any(|expr| self.expression(expr))
    }

    fn property_key(&self, key: &PropertyKey) -> bool {
        key.as_expression().is_some_and(|key| self.expression(key))
    }

    fn binding_pattern(&self, pattern: &BindingPattern) -> bool {
        match pattern {
            BindingPattern::BindingIdentifier(_) => false,
            BindingPattern::AssignmentPattern(pattern) => self.expression(&pattern.right),
            BindingPattern::ObjectPattern(pattern) => pattern.properties.iter().any(|property| {
                self.property_key(&property.key) || self.binding_pattern(&property.value)
            }),
            BindingPattern::ArrayPattern(pattern) => pattern
                .elements
                .iter()
                .filter_map(ArrayPatternElement::as_binding_pattern)
                .any(|element| self.binding_pattern(element)),
        }
    }

    fn assignment_target(&self, target: &AssignmentTarget) -> bool {
        match target {
            AssignmentTarget::ArrayAssignmentTarget(array) => array
                .elements
                .iter()
                .filter_map(ArrayAssignmentTargetElement::as_assignment_target_maybe_default)
                .any(|element| self.assignment_target_maybe_default(element)),
            AssignmentTarget::ObjectAssignmentTarget(object) => {
                object.properties.iter().any(|property| match property {
                    AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(property) => {
                        property.init.as_ref().is_some_and(|init| self.expression(init))
                    }
                    AssignmentTargetProperty::AssignmentTargetPropertyProperty(property) => {
                        self.property_key(&property.name)
                            || self.assignment_target_maybe_default(&property.binding)
                    }
                })
            }
            _ => target.as_member_expression().is_some_and(|member| self.member(member)),
        }
    }

    fn assignment_target_maybe_default(&self, target: &AssignmentTargetMaybeDefault) -> bool {
        match target {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(target) => {
                self.expression(&target.init)
            }
            _ => self.assignment_target(target.to_assignment_target()),
        }
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::{TestCase, Tester};

    let pass = vec![
        (
            "
          /**
           * @yields Foo.
           */
          function * quux () {

            yield foo;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {string} Foo.
           */
          function * quux () {

            yield foo;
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
          function * quux () {
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {undefined} Foo.
           */
          function * quux () {}
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields { void } Foo.
           */
          function quux () {}
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields Foo.
           * @abstract
           */
          function * quux () {
            throw new Error('must be implemented by subclass!');
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields Foo.
           * @virtual
           */
          function * quux () {
            throw new Error('must be implemented by subclass!');
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields Foo.
           * @constructor
           */
          function * quux () {
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @interface
           */
          class Foo {
            /**
             * @yields {string}
             */
            * bar () {
            }
          }
      ",
            None,
            None,
        ),
        // Disabled: `settings.jsdoc.mode` is not supported yet, so `@record` is not skipped.
        // (
        // "
        // /**
        // * @record
        // */
        // class Foo {
        // /**
        // * @yields {string}
        // */
        // * bar () {
        // }
        // }
        // ",
        // None,
        // Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "closure" } } })),
        // ),
        (
            "
          /**
           * @yields {undefined} Foo.
           */
          function * quux () {
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {void} Foo.
           */
          function * quux () {
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {never} Foo.
           */
          function * quux () {
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {void} Foo.
           */
          function * quux () {
            yield undefined;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {void} Foo.
           */
          function * quux () {
            yield;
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
          function * quux () {
            yield undefined;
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
          function * quux () {
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            try {
              yield true;
            } catch (err) {
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            try {
            } finally {
              yield true;
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            try {
              yield;
            } catch (err) {
            }
            yield true;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            try {
              something();
            } catch (err) {
              yield true;
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            switch (true) {
            case 'abc':
              yield true;
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            switch (true) {
            case 'abc':
              yield;
            }
            yield true;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            for (const i of abc) {
              yield true;
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            for (const a in b) {
              yield true;
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            for (let i=0; i<n; i+=1) {
              yield true;
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            while(true) {
              yield true
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            do {
              yield true
            }
            while(true)
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            if (true) {
              yield;
            }
            yield true;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            if (true) {
              yield true;
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            var a = {};
            with (a) {
              yield true;
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {true}
           */
          function * quux () {
            if (true) {
              yield;
            } else {
              yield true;
            }
            yield;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @next {void}
           */
          function * quux (foo) {

          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {SomeType}
           */
          function * quux (foo) {
            const a = yield;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {SomeType}
           */
          function * quux (foo) {
            const a = yield 5;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {never}
           */
          function * quux (foo) {

          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        // Additional cases
        ("/** @yields {string|undefined} */ function * quux () {}", None, None),
        ("/** @yields {string} */ function * quux () { if (yield 'a') {} }", None, None),
        ("/** @yields {string} */ function * quux () { const { a = yield 'a' } = b; }", None, None),
        ("/** @yields {string} */ function * quux () { [a = yield 'a'] = b; }", None, None),
        ("/** @yields {string} */ function * quux () { x = { [yield 'a']() {} }; }", None, None),
        (
            "/** @yields {string} */ function * quux () { yield 'a'; }",
            Some(serde_json::json!([{"contexts":["FunctionDeclaration",{"context":"any"}]}])),
            None,
        ),
        ("/** @yields {void | number} */ function * quux () {}", None, None),
        ("/** @yields {*} */ function * quux () {}", None, None),
        ("/** @yields {any} */ function * quux () {}", None, None),
        ("/** @yields {string} */ function * quux () { const a = (yield 'a'); }", None, None),
        ("/** @yields {string} */ function * quux () { foo(yield 'a'); }", None, None),
        ("/** @yields {string} */ const quux = function * () { yield 'a'; };", None, None),
        ("/** @yields {string} */ export function * quux () { yield 'a'; }", None, None),
        (
            "/**
              * @yields {string}
              * @private
              */
             function * quux () {}",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"ignorePrivate":true}}})),
        ),
        (
            "/**
              * @yields {string}
              * @internal
              */
             function * quux () {}",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"ignoreInternal":true}}})),
        ),
        (
            "class Foo {
               /** @yields {string} */
               constructor () {}
             }",
            None,
            None,
        ),
        (
            "/** @interface */
             export class Foo {
               /** @yields {string} */
               * bar () {}
             }",
            None,
            None,
        ),
        (
            "/**
              * @yields {string}
              */
             function * quux () {
               yield 'a';
             }",
            Some(serde_json::json!([{"checkGeneratorsOnly":true}])),
            None,
        ),
        (
            "/**
              * @next {string}
              */
             function * quux () {}",
            None,
            None,
        ),
        (
            "/**
              * @next {string|undefined}
              */
             function * quux () {}",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "/**
              * @yields {string}
              */
             function * quux () {
               const a = yield 'a';
             }",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
    ];
    let mut pass = pass.into_iter().map(TestCase::from).collect::<Vec<_>>();
    // Overload signatures are not checked.
    pass.push(TestCase::from((
        "class Foo {
           /** @yields {string} */
           bar(): Generator<string>;
           * bar () {
             yield 'a';
           }
         }",
        None,
        None,
        Some(PathBuf::from("test.ts")),
    )));

    let fail = vec![
        (
            "
          /**
           * @yields
           */
          function * quux (foo) {

          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"checkGeneratorsOnly":true}])),
            None,
        ),
        (
            "
          /**
           * @next
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"checkGeneratorsOnly":true,"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {SomeType}
           */
          function * quux (foo) {

          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {SomeType}
           */
          function * quux (foo) {
            yield;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @next {SomeType}
           */
          function * quux (foo) {
            yield 5;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "
          /**
           * @yield
           */
          function * quux (foo) {

          }
      ",
            None,
            Some(
                serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"yields":"yield"}}}}),
            ),
        ),
        (
            "
          /**
           * @yield-returns {Something}
           */
          function * quux (foo) {
            yield;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            Some(
                serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"next":"yield-returns"}}}}),
            ),
        ),
        (
            "
          /**
           * @yields {undefined} Foo.
           * @yields {String} Foo.
           */
          function * quux () {

            yield foo;
          }
        ",
            None,
            None,
        ),
        (
            "
          class Foo {
            /**
             * @yields {string}
             */
            * bar () {
            }
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields
           */
          function * quux () {

          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"yields":false}}}})),
        ),
        (
            "
          /**
           * @next
           */
          function * quux () {

          }
      ",
            Some(serde_json::json!([{"next":true}])),
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"next":false}}}})),
        ),
        (
            "
        /**
         * @yields {string}
         */
        function * f () {
          function * g() {
            yield 'foo'
          }
        }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {Promise<void>}
           */
          async function * quux() {}
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {Promise<void>}
           */
          const quux = async function * () {}
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @yields {never} Foo.
           */
          function * quux () {
            yield 5;
          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @next {never}
           */
          function * quux (foo) {
            const a = yield;
          }
      ",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        // Additional cases
        ("/** @yields {Promise<void>} */ function * quux () {}", None, None),
        // Like eslint-plugin-jsdoc, `yield` under these nodes is not found.
        ("/** @yields {string} */ async function * quux () { await (yield 'a'); }", None, None),
        ("/** @yields {string} */ function * quux () { throw yield 'a'; }", None, None),
        ("/** @yields {string} */ function * quux () { new Foo(yield 'a'); }", None, None),
        ("/** @yields {string} */ function * quux () { while (yield 'a') {} }", None, None),
        ("/** @yields {string} */ function * quux () { foo((yield 'a')()); }", None, None),
        ("/** @yields {(string|undefined)} */ function * quux () {}", None, None),
        ("/** @yields {() => void | undefined} */ function * quux () {}", None, None),
        ("/** @yields {string} */ function * quux () { yield; }", None, None),
        (
            "/** @yields {string} */ function * quux () { [1].map(function * () { yield 1; }); }",
            None,
            None,
        ),
        ("/** @yields {string} */ const quux = () => {};", None, None),
        ("/** @yields {string} */ export default function * () {}", None, None),
        (
            "const obj = {
               /** @yields {string} */
               * quux () {}
             };",
            None,
            None,
        ),
        (
            "/**
              * @next {string}
              */
             function * quux () {
               let a;
               a = yield;
             }",
            Some(serde_json::json!([{"next":true}])),
            None,
        ),
        (
            "/**
              * @yields {string}
              */
             function * quux () {}",
            None,
            Some(
                serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"yields":{"message":"Do not use `@yields`."}}}}}),
            ),
        ),
        (
            "/**
              * @yields {string}
              * @yields {number}
              */
             function * quux () {}",
            None,
            None,
        ),
    ];
    let fail = fail.into_iter().map(TestCase::from).collect::<Vec<_>>();

    Tester::new(RequireYieldsCheck::NAME, RequireYieldsCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
