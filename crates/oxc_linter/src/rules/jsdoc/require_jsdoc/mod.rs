use std::ops::Deref;

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::*};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::NodeId;
use oxc_span::Span;

use crate::{
    config::JSDocContext,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

mod comment;
mod estree;
mod export_parser;
mod selector;

use comment::CommentSettings;
use estree::{Tree, Value};
use export_parser::{ExportOptions, Exports, is_uncommented_export};
use selector::Selector;

fn missing_jsdoc_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing JSDoc comment.")
        .with_help("Add a JSDoc comment above this declaration.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireJsdoc(Box<RequireJsdocConfig>);

impl Deref for RequireJsdoc {
    type Target = RequireJsdocConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// `true`, `false`, or a string such as `"no-setter"`.
#[derive(Debug, Clone, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(untagged)]
pub enum AccessorCheck {
    Bool(bool),
    Str(String),
}

impl Default for AccessorCheck {
    fn default() -> Self {
        Self::Bool(true)
    }
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct PublicOnlyOptions {
    /// Only check the node's ancestors to find out whether it is exported.
    ancestors_only: Option<bool>,
    /// Check CommonJS exports (`module.exports`, `exports.foo`). Defaults to `true`.
    cjs: Option<bool>,
    /// Check ESM exports. Defaults to `true`.
    esm: Option<bool>,
    /// Check globals assigned to `window`. Defaults to `false`.
    window: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum PublicOnly {
    Bool(bool),
    Options(PublicOnlyOptions),
}

impl Default for PublicOnly {
    fn default() -> Self {
        Self::Bool(false)
    }
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[expect(non_snake_case)]
pub struct RequireOptions {
    /// Check arrow functions such as `const a = () => {}`. Defaults to `false`.
    ArrowFunctionExpression: Option<bool>,
    /// Check class declarations such as `class A {}`. Defaults to `false`.
    ClassDeclaration: Option<bool>,
    /// Check class expressions such as `const A = class {}`. Defaults to `false`.
    ClassExpression: Option<bool>,
    /// Check function declarations such as `function a() {}`. Defaults to `true`.
    FunctionDeclaration: Option<bool>,
    /// Check function expressions such as `const a = function () {}`. Defaults to `false`.
    FunctionExpression: Option<bool>,
    /// Check class methods such as `class A { b() {} }`. Defaults to `false`.
    MethodDefinition: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireJsdocConfig {
    /// Check every function expression, not only those assigned to a variable, a property or
    /// a default export.
    check_all_function_expressions: bool,
    /// Check constructors. `exemptEmptyConstructors` can still skip empty ones.
    check_constructors: bool,
    /// Check getters. `"no-setter"` checks a getter only when it has no setter.
    check_getters: AccessorCheck,
    /// Check setters. `"no-getter"` checks a setter only when it has no getter.
    check_setters: AccessorCheck,
    /// Extra AST selectors to check, such as `TSInterfaceDeclaration` or
    /// `ExportNamedDeclaration > VariableDeclaration`. An object entry may set
    /// `inlineCommentBlock` (insert `/** */` on one line when fixing) and `minLineCount`.
    /// Defaults to `settings.jsdoc.contexts`.
    contexts: Option<Vec<JSDocContext>>,
    /// Insert an empty JSDoc block when fixing.
    enable_fixer: bool,
    /// Skip constructors without parameters or return values. As in eslint-plugin-jsdoc, this is
    /// `true` only when no options object is given; an options object without it sets it to
    /// `false`.
    #[serde(default)]
    exempt_empty_constructors: bool,
    /// Skip functions without parameters or return values.
    exempt_empty_functions: bool,
    /// Skip the implementation of an overloaded function.
    exempt_overloaded_implementations: bool,
    /// Text to put inside the inserted JSDoc block.
    fixer_message: String,
    /// The minimum number of lines a node needs before it is checked.
    min_line_count: Option<u32>,
    /// Only report exported nodes. `true` or an object with `ancestorsOnly`, `cjs`, `esm` and
    /// `window`.
    public_only: PublicOnly,
    /// The node types to check.
    require: RequireOptions,
    /// Look for a JSDoc block above the overload signatures of a function.
    skip_intervening_overloaded_declarations: bool,
}

impl Default for RequireJsdocConfig {
    fn default() -> Self {
        Self {
            check_all_function_expressions: false,
            check_constructors: true,
            check_getters: AccessorCheck::Bool(true),
            check_setters: AccessorCheck::Bool(true),
            contexts: None,
            enable_fixer: true,
            exempt_empty_constructors: true,
            exempt_empty_functions: false,
            exempt_overloaded_implementations: false,
            fixer_message: String::new(),
            min_line_count: None,
            public_only: PublicOnly::Bool(false),
            require: RequireOptions::default(),
            skip_intervening_overloaded_declarations: true,
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a JSDoc block on function declarations by default. The `require` option
    /// adds arrow functions, classes, function expressions and methods, and `contexts`
    /// adds any AST selector. `publicOnly` limits reports to exported code.
    ///
    /// ### Why is this bad?
    ///
    /// Undocumented functions and classes are harder to use correctly, and their intent is
    /// easy to lose.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// function quux(foo) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * Does something with foo.
    ///  */
    /// function quux(foo) {}
    /// ```
    RequireJsdoc,
    jsdoc,
    pedantic,
    fix,
    config = RequireJsdocConfig,
    version = "next",
    short_description = "Requires a JSDoc block on functions, classes and other configured nodes.",
);

/// The node types handled by eslint-plugin-jsdoc's dedicated listeners. A `contexts` entry
/// with one of these names enables the dedicated check instead of a selector.
const BUILTIN_CONTEXTS: [&str; 6] = [
    "ArrowFunctionExpression",
    "ClassDeclaration",
    "ClassExpression",
    "FunctionDeclaration",
    "FunctionExpression",
    "MethodDefinition",
];

struct CheckInfo<'s> {
    is_function_context: bool,
    selector: Option<&'s str>,
}

struct Runner<'r, 'a, 'c> {
    rule: &'r RequireJsdocConfig,
    ctx: &'c LintContext<'a>,
    tree: Tree<'a, 'c>,
    contexts: &'r [JSDocContext],
    comment_settings: CommentSettings,
    export_options: Option<ExportOptions>,
    exports: Option<Exports>,
    program: NodeId,
}

impl Rule for RequireJsdoc {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let contexts: &[JSDocContext] =
            self.contexts.as_deref().or(settings.contexts.as_deref()).unwrap_or_default();
        let export_options = match &self.public_only {
            PublicOnly::Bool(false) => None,
            PublicOnly::Bool(true) => Some(PublicOnlyOptions::default()),
            PublicOnly::Options(options) => Some(options.clone()),
        }
        .map(|options| ExportOptions {
            ancestors_only: options.ancestors_only.unwrap_or(false),
            esm: options.esm.unwrap_or(true),
            init_module_exports: options.cjs.unwrap_or(true),
            init_window: options.window.unwrap_or(false),
        });
        let tree = Tree::new(ctx.nodes(), ctx.source_text(), ctx.comments());
        let program = ctx.nodes().iter().next().map(oxc_semantic::AstNode::id);
        let Some(program) = program else { return };
        let mut runner = Runner {
            rule: self,
            ctx,
            tree,
            contexts,
            comment_settings: CommentSettings {
                min_lines: settings.min_lines,
                max_lines: settings.max_lines,
                skip_invoked_expressions: settings.skip_invoked_expressions_for_comment_finding,
            },
            export_options,
            exports: None,
            program,
        };

        let selectors: Vec<(&str, Selector)> = contexts
            .iter()
            .filter_map(JSDocContext::context)
            .filter(|context| !BUILTIN_CONTEXTS.contains(context))
            .map(|context| (context, selector::parse(context)))
            .collect();

        for node in ctx.nodes().iter() {
            let id = node.id();
            if !runner.tree.is_estree_node(id) {
                continue;
            }
            runner.run_builtin(id);
            for (source, selector) in &selectors {
                if selector.matches(&runner.tree, id) {
                    runner.check(
                        &CheckInfo { is_function_context: false, selector: Some(source) },
                        id,
                    );
                }
            }
        }
    }
}

impl<'a> Runner<'_, 'a, '_> {
    fn has_option(&self, name: &str) -> bool {
        let required = match name {
            "ArrowFunctionExpression" => self.rule.require.ArrowFunctionExpression.unwrap_or(false),
            "ClassDeclaration" => self.rule.require.ClassDeclaration.unwrap_or(false),
            "ClassExpression" => self.rule.require.ClassExpression.unwrap_or(false),
            "FunctionDeclaration" => self.rule.require.FunctionDeclaration.unwrap_or(true),
            "FunctionExpression" => self.rule.require.FunctionExpression.unwrap_or(false),
            "MethodDefinition" => self.rule.require.MethodDefinition.unwrap_or(false),
            _ => false,
        };
        required || self.contexts.iter().any(|context| context.context() == Some(name))
    }

    /// Whether the function or arrow is assigned, default-exported, or a property value.
    fn is_assigned_function(&self, id: NodeId) -> bool {
        let Some(parent) = self.tree.parent(id) else { return false };
        match self.tree.type_name(parent).as_ref() {
            "AssignmentExpression" | "ExportDefaultDeclaration" | "VariableDeclarator" => true,
            "ClassProperty" | "ObjectProperty" | "Property" | "PropertyDefinition" => {
                matches!(self.tree.field(parent, "value"), Value::Node(value) if value == id)
            }
            _ => false,
        }
    }

    fn run_builtin(&mut self, id: NodeId) {
        let function_context = CheckInfo { is_function_context: true, selector: None };
        let class_context = CheckInfo { is_function_context: false, selector: None };
        match self.tree.type_name(id).as_ref() {
            "ArrowFunctionExpression" => {
                if self.has_option("ArrowFunctionExpression") && self.is_assigned_function(id) {
                    self.check(&function_context, id);
                }
            }
            "ClassDeclaration" => {
                if self.has_option("ClassDeclaration") {
                    self.check(&class_context, id);
                }
            }
            "ClassExpression" => {
                if self.has_option("ClassExpression") {
                    self.check(&class_context, id);
                }
            }
            "FunctionDeclaration" => {
                if self.has_option("FunctionDeclaration") {
                    self.check(&function_context, id);
                }
            }
            "FunctionExpression" => {
                if self.has_option("FunctionExpression")
                    && (self.rule.check_all_function_expressions || self.is_assigned_function(id))
                {
                    self.check(&function_context, id);
                }
            }
            "MethodDefinition" => {
                if self.has_option("MethodDefinition")
                    && let Value::Node(value) = self.tree.field(id, "value")
                {
                    self.check(
                        &CheckInfo {
                            is_function_context: true,
                            selector: Some("MethodDefinition"),
                        },
                        value,
                    );
                }
            }
            _ => {}
        }
    }

    fn line_count(&self, id: NodeId) -> u32 {
        let text = self.tree.text(self.tree.span(id));
        u32::try_from(text.matches('\n').count()).unwrap_or(u32::MAX).saturating_add(1)
    }

    /// `checkJsDoc`
    fn check(&mut self, info: &CheckInfo, id: NodeId) {
        let has_context_line_count =
            self.contexts.iter().any(|context| context.min_line_count().is_some());
        if self.rule.min_line_count.is_some() || has_context_line_count {
            let line_count = self.line_count(id);
            let under = |count: Option<u32>| count.is_some_and(|count| count > line_count);
            if under(self.rule.min_line_count) {
                return;
            }
            let selector = info.selector.map_or_else(|| self.tree.type_name(id), Into::into);
            let context_count = self
                .contexts
                .iter()
                .find(|context| {
                    matches!(context, JSDocContext::Object { .. })
                        && context.context() == Some(selector.as_ref())
                })
                .and_then(JSDocContext::min_line_count);
            if under(context_count) {
                return;
            }
        }

        if self.rule.exempt_overloaded_implementations && self.is_function_with_overload(id) {
            return;
        }

        if self
            .tree
            .get_jsdoc_comment(
                id,
                self.comment_settings,
                self.rule.skip_intervening_overloaded_declarations,
            )
            .is_some()
        {
            return;
        }

        if self.exempt_special_methods(id) {
            return;
        }

        if ((self.rule.exempt_empty_functions && info.is_function_context)
            || (self.rule.exempt_empty_constructors && self.is_constructor(id)))
            && self.parameter_count(id) == 0
            && !self.has_return_value(id)
        {
            return;
        }

        if self.is_exempted_implementer(id) {
            return;
        }

        if let Some(options) = self.export_options
            && !is_uncommented_export(
                &self.tree,
                self.program,
                id,
                options,
                self.comment_settings,
                &mut self.exports,
            )
        {
            return;
        }

        self.report(id);
    }

    fn report(&self, id: NodeId) {
        let span = self.tree.span(id);
        // eslint-plugin-jsdoc reports from the node's start to column 0 of the next line. The
        // label covers the same first line but ends at its last character.
        let line_end = self.tree.source_text[span.start as usize..]
            .find(['\n', '\r'])
            .map_or(span.end, |offset| span.start + u32::try_from(offset).unwrap_or(0));
        let label = Span::new(span.start, line_end.min(span.end).max(span.start));
        let diagnostic = missing_jsdoc_diagnostic(label);
        if !self.rule.enable_fixer {
            self.ctx.diagnostic(diagnostic);
            return;
        }
        let settings = &self.ctx.settings().jsdoc;
        let lines = if settings.min_lines == 0 && settings.max_lines >= 1 {
            1
        } else {
            settings.min_lines as usize
        };
        let mut base = self.tree.reduced_node(id, false);
        if let Some(decorator) = self.tree.decorator(base) {
            base = decorator;
        }
        let base_start = self.tree.span(base).start;
        let line_start = self.tree.line_start(base_start);
        let prefix = &self.tree.source_text[line_start as usize..base_start as usize];
        let leading: String = prefix.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let indent = format!("{leading} ");
        let node_type = self.tree.type_name(id);
        let inline = self.contexts.iter().any(|context| {
            matches!(context, JSDocContext::Object { .. })
                && context.context() == Some(node_type.as_ref())
                && context.inline_comment_block()
        });
        let message = &self.rule.fixer_message;
        let mut insertion = if inline {
            format!("/** {message}")
        } else {
            format!("/**\n{indent}*{message}\n{indent}")
        };
        insertion.push_str("*/");
        insertion.push_str(&"\n".repeat(lines));
        insertion.push_str(&indent[..indent.len() - 1]);
        self.ctx.diagnostic_with_fix(diagnostic, |fixer| {
            fixer.insert_text_before_range(Span::empty(base_start), insertion)
        });
    }

    // -------------------------------------------------------------------------
    // Exemptions
    // -------------------------------------------------------------------------

    fn parent_kind_value(&self, id: NodeId) -> Option<String> {
        let parent = self.tree.parent(id)?;
        match self.tree.field(parent, "kind") {
            Value::Str(kind) => Some(kind.into_owned()),
            _ => None,
        }
    }

    fn is_constructor(&self, id: NodeId) -> bool {
        (self.tree.type_name(id) == "MethodDefinition"
            && matches!(self.tree.field(id, "kind"), Value::Str(kind) if kind == "constructor"))
            || self.parent_kind_value(id).as_deref() == Some("constructor")
    }

    fn key_name(&self, id: NodeId) -> Option<String> {
        match self.tree.field(id, "key") {
            Value::Node(key) => match self.tree.field(key, "name") {
                Value::Str(name) => Some(name.into_owned()),
                _ => None,
            },
            _ => None,
        }
    }

    /// `hasAccessorPair`
    fn has_accessor_pair(&self, accessor: NodeId) -> bool {
        let Value::Str(kind) = self.tree.field(accessor, "kind") else { return false };
        let opposite = if kind == "get" { "set" } else { "get" };
        let name = self.key_name(accessor);
        let Some(container) = self.tree.parent(accessor) else { return false };
        self.tree.children(container).iter().any(|sibling| {
            matches!(self.tree.field(*sibling, "kind"), Value::Str(k) if k == opposite)
                && self.key_name(*sibling) == name
        })
    }

    /// `exemptSpeciaMethods` with an empty JSDoc block.
    fn exempt_special_methods(&self, id: NodeId) -> bool {
        if !self.rule.check_constructors && self.is_constructor(id) {
            return true;
        }
        let parent_kind = self.parent_kind_value(id);
        let exempt_accessor = |check: &AccessorCheck, pair_option: &str| match check {
            AccessorCheck::Bool(false) => true,
            AccessorCheck::Str(value) if value.is_empty() => true,
            AccessorCheck::Str(value) if value == pair_option => {
                self.tree.parent(id).is_some_and(|parent| self.has_accessor_pair(parent))
            }
            _ => false,
        };
        match parent_kind.as_deref() {
            Some("get") => exempt_accessor(&self.rule.check_getters, "no-setter"),
            Some("set") => exempt_accessor(&self.rule.check_setters, "no-getter"),
            _ => false,
        }
    }

    fn formal_parameters(&self, id: NodeId) -> Option<(usize, bool)> {
        let count = |params: &FormalParameters, this_param: bool| {
            params.items.len() + usize::from(params.rest.is_some()) + usize::from(this_param)
        };
        match self.tree.kind(id) {
            AstKind::Function(func) => Some((count(&func.params, func.this_param.is_some()), true)),
            AstKind::ArrowFunctionExpression(arrow) => Some((count(&arrow.params, false), true)),
            AstKind::TSMethodSignature(sig) => {
                Some((count(&sig.params, sig.this_param.is_some()), true))
            }
            AstKind::TSFunctionType(func) => {
                Some((count(&func.params, func.this_param.is_some()), true))
            }
            AstKind::TSCallSignatureDeclaration(sig) => {
                Some((count(&sig.params, sig.this_param.is_some()), true))
            }
            AstKind::TSConstructSignatureDeclaration(sig) => {
                Some((count(&sig.params, false), true))
            }
            _ => None,
        }
    }

    /// `getFunctionParameterNames(node).length`
    fn parameter_count(&self, id: NodeId) -> usize {
        if let AstKind::TSPropertySignature(sig) = self.tree.kind(id)
            && let Some(annotation) = &sig.type_annotation
            && let TSType::TSFunctionType(func) = &annotation.type_annotation
        {
            return func.params.items.len()
                + usize::from(func.params.rest.is_some())
                + usize::from(func.this_param.is_some());
        }
        if let Some((count, _)) = self.formal_parameters(id) {
            return count;
        }
        if let Value::Node(value) = self.tree.field(id, "value")
            && let Some((count, _)) = self.formal_parameters(value)
        {
            return count;
        }
        0
    }

    fn has_return_value(&self, id: NodeId) -> bool {
        match self.tree.kind(id) {
            AstKind::MethodDefinition(method) => function_has_return_value(&method.value),
            AstKind::Function(func) => function_has_return_value(func),
            AstKind::ArrowFunctionExpression(arrow) => match &arrow.body {
                ArrowFunctionBody::FunctionBody(body) => statements_have_return(&body.statements),
                expression => {
                    let is_void_promise = matches!(
                        expression,
                        ArrowFunctionBody::NewExpression(new_expr)
                            if matches!(&new_expr.callee, Expression::Identifier(ident) if ident.name == "Promise")
                                && new_expr.type_arguments.as_ref().is_some_and(|args| {
                                    matches!(args.params.first(), Some(TSType::TSVoidKeyword(_)))
                                })
                    );
                    !is_void_promise
                }
            },
            AstKind::TSMethodSignature(sig) => return_type_has_value(sig.return_type.as_deref()),
            AstKind::TSFunctionType(func) => return_type_has_value(Some(&func.return_type)),
            _ => false,
        }
    }

    /// `isFunctionWithOverload`
    fn is_function_with_overload(&self, id: NodeId) -> bool {
        let AstKind::Function(func) = self.tree.kind(id) else { return false };
        if func.r#type != FunctionType::FunctionDeclaration {
            return false;
        }
        let Some(parent) = self.tree.parent(id) else { return false };
        let child = match self.tree.kind(parent) {
            AstKind::Program(_) => id,
            AstKind::ExportDeclaration(_)
                if self
                    .tree
                    .parent(parent)
                    .is_some_and(|p| matches!(self.tree.kind(p), AstKind::Program(_))) =>
            {
                parent
            }
            _ => return false,
        };
        let name = func.id.as_ref().map(|id| id.name.as_str());
        let Some(prev) = self.tree.prev_sibling(child) else { return false };
        let declare_name = |kind: AstKind<'a>| match kind {
            AstKind::Function(prev_func) if prev_func.r#type == FunctionType::TSDeclareFunction => {
                Some(prev_func.id.as_ref().map(|id| id.name.as_str()))
            }
            _ => None,
        };
        match self.tree.kind(prev) {
            AstKind::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(prev_func)
                    if prev_func.r#type == FunctionType::TSDeclareFunction =>
                {
                    prev_func.id.as_ref().map(|id| id.name.as_str()) == name
                }
                _ => false,
            },
            kind => declare_name(kind).is_some_and(|prev_name| prev_name == name),
        }
    }

    /// `isExemptedImplementer`: a class method whose interface method is documented.
    fn is_exempted_implementer(&self, id: NodeId) -> bool {
        if self.tree.type_name(id) != "FunctionExpression" {
            return false;
        }
        let Some(method) = self.tree.parent(id) else { return false };
        let AstKind::MethodDefinition(method_def) = self.tree.kind(method) else { return false };
        let Some(class_body) = self.tree.parent(method) else { return false };
        let Some(class) = self.tree.parent(class_body) else { return false };
        let AstKind::Class(class_node) = self.tree.kind(class) else { return false };
        if class_node.r#type != ClassType::ClassDeclaration
            || !self.ctx.source_type().is_typescript()
        {
            return false;
        }
        let PropertyKey::StaticIdentifier(method_name) = &method_def.key else { return false };
        let scoping = self.ctx.scoping();
        let scope_id = self.ctx.nodes().get_node(id).scope_id();
        for implement in &class_node.implements {
            let TSTypeName::IdentifierReference(interface_name) = &implement.expression else {
                continue;
            };
            let Some(symbol_id) = scoping.find_binding(scope_id, interface_name.name) else {
                continue;
            };
            for declaration in scoping.symbol_declarations(symbol_id) {
                let AstKind::TSInterfaceDeclaration(interface) = self.ctx.nodes().kind(declaration)
                else {
                    continue;
                };
                let member = interface.body.body.iter().find(|member| {
                    let key = match member {
                        TSSignature::TSMethodSignature(sig) => &sig.key,
                        TSSignature::TSPropertySignature(sig) => &sig.key,
                        _ => return false,
                    };
                    matches!(key, PropertyKey::StaticIdentifier(key) if key.name == method_name.name)
                });
                if let Some(member) = member
                    && self
                        .tree
                        .get_jsdoc_comment(
                            oxc_syntax::node::GetNodeId::node_id(member),
                            self.comment_settings,
                            false,
                        )
                        .is_some()
                {
                    return true;
                }
            }
        }
        false
    }
}

fn return_type_has_value(return_type: Option<&TSTypeAnnotation>) -> bool {
    return_type.is_some_and(|annotation| {
        !matches!(
            annotation.type_annotation,
            TSType::TSNeverKeyword(_) | TSType::TSUndefinedKeyword(_) | TSType::TSVoidKeyword(_)
        )
    })
}

/// `hasReturnValue` for functions.
fn function_has_return_value(func: &Function) -> bool {
    match func.r#type {
        FunctionType::TSDeclareFunction => return_type_has_value(func.return_type.as_deref()),
        _ => func.body.as_ref().is_some_and(|body| statements_have_return(&body.statements)),
    }
}

fn statements_have_return(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| {
        !matches!(statement, Statement::FunctionDeclaration(_)) && statement_has_return(statement)
    })
}

/// `hasReturnValue` for statements.
fn statement_has_return(statement: &Statement) -> bool {
    match statement {
        Statement::BlockStatement(block) => statements_have_return(&block.body),
        Statement::DoWhileStatement(stmt) => statement_has_return(&stmt.body),
        Statement::ForInStatement(stmt) => statement_has_return(&stmt.body),
        Statement::ForOfStatement(stmt) => statement_has_return(&stmt.body),
        Statement::ForStatement(stmt) => statement_has_return(&stmt.body),
        Statement::LabeledStatement(stmt) => statement_has_return(&stmt.body),
        Statement::WhileStatement(stmt) => statement_has_return(&stmt.body),
        Statement::WithStatement(stmt) => statement_has_return(&stmt.body),
        Statement::IfStatement(stmt) => {
            statement_has_return(&stmt.consequent)
                || stmt.alternate.as_ref().is_some_and(statement_has_return)
        }
        Statement::ReturnStatement(stmt) => stmt.argument.is_some(),
        Statement::SwitchStatement(stmt) => {
            stmt.cases.iter().any(|case| case.consequent.iter().any(statement_has_return))
        }
        Statement::TryStatement(stmt) => {
            statements_have_return(&stmt.block.body)
                || stmt
                    .handler
                    .as_ref()
                    .is_some_and(|handler| statements_have_return(&handler.body.body))
                || stmt
                    .finalizer
                    .as_ref()
                    .is_some_and(|finalizer| statements_have_return(&finalizer.body))
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r"
        /**
         *
         */
    ",
            None,
            None,
        ),
        (
            r"
       /**
        * @func myFunction
        */

       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 2, "minLines": 0}}})),
        ),
        (
            r"
     /**
      * @func myFunction
      */


     function myFunction() {

     }
     ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 3, "minLines": 0}}})),
        ),
        (
            r"
        /** @func myFunction */  function myFunction() {

        }
   ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 0, "minLines": 0}}})),
        ),
        (
            r"
        /**
         * @func myFunction
         */

        function myFunction() {

        }
    ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 3, "minLines": 2}}})),
        ),
        (
            r"function myFunction() {}",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"var myFunction = function() {}",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       * Description for A.
       */
      class A {
          /**
           * Description for constructor.
           * @param {object[]} xs - xs
           */
          constructor(xs) {
              this.a = xs;
          }
      }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"/**
        * Description for A.
        */
       class App extends Component {
           /**
            * Description for constructor.
            * @param {object[]} xs - xs
            */
           constructor(xs) {
               this.a = xs;
           }
       }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"/**
       * Description for A.
       */
      export default class App extends Component {
          /**
           * Description for constructor.
           * @param {object[]} xs - xs
           */
          constructor(xs) {
              this.a = xs;
          }
      }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"/**
         * Description for A.
         */
        export class App extends Component {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"class A {
          constructor(xs) {
              this.a = xs;
          }
      }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r"/**
       * Function doing something
       */
       var myFunction = () => {}",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"/**
       * Function doing something
       */
       var myFunction = function () {}",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"/**
       * Function doing something
       */
       var myFunction = () => {}",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": false}}])),
            None,
        ),
        (
            r"/**
        Function doing something
       */
       var myFunction = () => () => {}",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"setTimeout(() => {}, 10);",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"/**
       JSDoc Block
       */
       var foo = function() {}",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"const foo = {/**
       JSDoc Block
       */
       bar() {}}",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"var foo = {/**
       JSDoc Block
       */
       bar: function() {}}",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r" var foo = { [function() {}]: 1 };",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
      function foo () {}
    ",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            None,
        ),
        (
            r"
      function foo () {
        return;
      }
    ",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            None,
        ),
        (
            r"
    /**
     * Class documentation
     */
     @logged
    export default class Foo {
     // ....
    }
    ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": false, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
    /**
     * Basic application controller.
     */
    @Controller()
    export class AppController {
      /**
       * Returns the application information.
       *
       * @returns ...
       */
      @Get('/info')
      public getInfo(): string {
        return 'OK';
      }
    }
    ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": false, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
    /**
     * Entity to represent a user in the system.
     */
    @Entity('users')
    export class User {
    }
    ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": false, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
    /**
     * Entity to represent a user in the system.
     */
    @Entity('users', getVal())
    export class User {
    }
    ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": false, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      class Foo {
          constructor() {}
      }
    ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      class Foo {
          constructor() {}
      }
    ",
            Some(
                serde_json::json!([{"checkConstructors": false, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
    /** Defines the current user's settings. */
    @Injectable({
      providedIn: 'root',
    })
    @State<Partial<UserSettingsStateModel>>
    ({
      name: 'userSettings',
      defaults: {
        isDev: !environment.production,
      },
    })
    export class UserSettingsState { }
    ",
            Some(serde_json::json!([{"require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
          function quux () {
          return 3;
        }

        function b () {}
      ",
            Some(serde_json::json!([{"minLineCount": 4}])),
            None,
        ),
        (
            r"
        /**
         * Array map function with overload for NonEmptyArray
         * @example
         * const data = [{value: 'value'}] as const;
         * const result1: NonEmptyReadonlyArray<'value'> = arrayMap(data, (value) => value.value); // pick type from data
         * const result2: NonEmptyReadonlyArray<'value'> = arrayMap<'value', typeof data>(data, (value) => value.value); // enforce output type
         * @template Target - The type of the array to map to
         * @template Source - The type of the array to map from
         * @param {Source} data - The array to map
         * @param {MapCallback<Target, Source>} callback - Callback function to map data from the array
         * @returns {AnyArrayType<Target>} Mapped array
         * @since v0.2.0
         */
        export function arrayMap<Target, Source extends NonEmptyArray<unknown> | NonEmptyReadonlyArray<unknown>>(
          data: Source,
          callback: MapCallback<Target, Source>,
        ): NonEmptyArray<Target>;
        export function arrayMap<Target, Source extends Array<unknown>>(data: Source, callback: MapCallback<Target, Source>): Array<Target>;
        export function arrayMap<Target, Source extends AnyArrayType>(data: Source, callback: MapCallback<Target, Source>): AnyArrayType<Target> {
          return data.map(callback);
        }
      ",
            Some(serde_json::json!([{"skipInterveningOverloadedDeclarations": true}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            None,
            None,
        ),
        (
            r"
        /**
         *
         */
        const quux = () => {
          /**
           *
           */
          function myFunction(foo?: string) {}
        };
      ",
            Some(
                serde_json::json!([{"exemptOverloadedImplementations": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Description for myFunction
         */
        function myFunction(foo: string): string
        function myFunction(foo: number): string
        function myFunction(...args: any[]) {
          return ''
        }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class Foo {
          /**
           * Description for bar
           */
          bar(foo: string): string
          bar(foo: number): string
          bar(...args: any[]) {
            return ''
          }
        }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
    ];

    let fail = vec![
        (
            r"
function quux (foo) {

}",
            None,
            None,
        ),
        (
            r"
       /**
        * @func myFunction
        */
       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 3, "minLines": 2}}})),
        ),
        (
            r"
       /**
        * @func myFunction
        */


       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 2}}})),
        ),
        (
            r"
       /** @func myFunction */ function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"minLines": 1}}})),
        ),
        (
            r"
       function myFunction() {

       }
       ",
            Some(serde_json::json!([{"enableFixer": false}])),
            None,
        ),
        (
            r"
          function quux (foo) {

          }",
            None,
            None,
        ),
        (
            r"
        function quux (foo) {

        }",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            None,
        ),
        (
            r"
        function quux (foo) {

        }",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            Some(serde_json::json!({"settings": {"jsdoc": {"minLines": 2}}})),
        ),
        (
            r"
      function myFunction() {}
      ",
            None,
            None,
        ),
        (
            r"/**
          * Description for A.
          */
         class A {
            constructor(xs) {
                 this.a = xs;
            }
         }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class A {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export default class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      var myFunction = () => {}
      ",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var myFunction = () => () => {}
      ",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var foo = function() {}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
      const foo = {bar() {}}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var foo = {bar: function() {}}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
        function foo (abc) {}
      ",
            Some(serde_json::json!([{"exemptEmptyFunctions": false}])),
            None,
        ),
        (
            r"
        function foo () {
          return true;
        }
      ",
            Some(serde_json::json!([{"exemptEmptyFunctions": false}])),
            None,
        ),
        (
            r"
      class MyClass {
        someProperty: boolean; // Flow type annotation.
      }
      ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": true, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      e = function () {
      };
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export class Class {
          test = 1;

          foo() {
              this.test = 2;
          }
      }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      class Dog {
        eat() {

        }
      }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r#"
      const hello = name => {
        document.body.textContent = "Hello, " + name + "!";
      };
      "#,
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      export const loginSuccessAction = (): BaseActionPayload => ({ type: LOGIN_SUCCESSFUL });
      ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      @Entity('users')
      export class User {}
      ",
            Some(serde_json::json!([{"require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor() {}
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": false, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor(notEmpty) {}
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor() {
                const notEmpty = true;
                return notEmpty;
            }
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        // Disabled: eslint-plugin-jsdoc reports the invalid `structuredTags` setting, which Oxlint
        // does not validate.
        // (
        //     r"
        //   /**
        //    *
        //    */
        //   function quux() {
        //
        //   }
        // ",
        //     None,
        //     Some(
        //         serde_json::json!({"settings": {"jsdoc": {"structuredTags": {"see": {"name": false, "required": ["name"]}}}}}),
        //     ),
        // ),
        (
            r"
      class Test {
        aFunc() {}
      }
      ",
            Some(
                serde_json::json!([{"checkConstructors": false, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": false, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      class Test {
        aFunc = () => {}
        anotherFunc() {}
      }
      ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "ClassDeclaration": false, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      requestAnimationFrame(draw)

      function bench() {
      }
      ",
            None,
            None,
        ),
        (
            r"
      function commandFinished () {
        return new Promise((resolve) => {
          client.on('ev', () => {
            resolve();
          });
        });
      }
      ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": true, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            Some(serde_json::json!([{"enableFixer": true, "fixerMessage": " TODO: add comment"}])),
            None,
        ),
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            Some(serde_json::json!([{"enableFixer": false, "fixerMessage": " TODO: add comment"}])),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        function b () {}
      ",
            Some(serde_json::json!([{"minLineCount": 2}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            Some(serde_json::json!([{"skipInterveningOverloadedDeclarations": false}])),
            None,
        ),
        (
            r"
        /**
         * Test function without param.
         */
        function myFunction(): void;
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(foo?: string) {}
      ",
            Some(serde_json::json!([{"skipInterveningOverloadedDeclarations": false}])),
            None,
        ),
    ];

    let fix = vec![
        (
            r"
function quux (foo) {

}",
            r"
/**
 *
 */
function quux (foo) {

}",
            None,
            None,
        ),
        (
            r"
       /**
        * @func myFunction
        */
       function myFunction() {

       }
       ",
            r"
       /**
        * @func myFunction
        */
       /**
        *
        */

       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 3, "minLines": 2}}})),
        ),
        (
            r"
       /**
        * @func myFunction
        */


       function myFunction() {

       }
       ",
            r"
       /**
        * @func myFunction
        */


       /**
        *
        */
       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"maxLines": 2}}})),
        ),
        (
            r"
       /** @func myFunction */ function myFunction() {

       }
       ",
            r"
       /** @func myFunction */ /**
        *
        */
       function myFunction() {

       }
       ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"minLines": 1}}})),
        ),
        // Reported without a fix, so the output is the input.
        (
            r"
       function myFunction() {

       }
       ",
            r"
       function myFunction() {

       }
       ",
            Some(serde_json::json!([{"enableFixer": false}])),
            None,
        ),
        (
            r"
          function quux (foo) {

          }",
            r"
          /**
           *
           */
          function quux (foo) {

          }",
            None,
            None,
        ),
        (
            r"
        function quux (foo) {

        }",
            r"
        /**
         *
         */
        function quux (foo) {

        }",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            None,
        ),
        (
            r"
        function quux (foo) {

        }",
            r"
        /**
         *
         */

        function quux (foo) {

        }",
            Some(serde_json::json!([{"exemptEmptyFunctions": true}])),
            Some(serde_json::json!({"settings": {"jsdoc": {"minLines": 2}}})),
        ),
        (
            r"
      function myFunction() {}
      ",
            r"
      /**
       *
       */
      function myFunction() {}
      ",
            None,
            None,
        ),
        (
            r"/**
          * Description for A.
          */
         class A {
            constructor(xs) {
                 this.a = xs;
            }
         }",
            r"/**
          * Description for A.
          */
         class A {
            /**
             *
             */
            constructor(xs) {
                 this.a = xs;
            }
         }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class A {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            r"
        /**
         *
         */
        class A {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            r"
        /**
         *
         */
        class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            r"
        /**
         *
         */
        export class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export default class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            r"
        /**
         *
         */
        export default class A extends B {
            /**
             * Description for constructor.
             * @param {object[]} xs - xs
             */
            constructor(xs) {
                this.a = xs;
            }
        }",
            Some(
                serde_json::json!([{"require": {"ClassDeclaration": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      var myFunction = () => {}
      ",
            r"
      /**
       *
       */
      var myFunction = () => {}
      ",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var myFunction = () => () => {}
      ",
            r"
      /**
       *
       */
      var myFunction = () => () => {}
      ",
            Some(serde_json::json!([{"require": {"ArrowFunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var foo = function() {}
      ",
            r"
      /**
       *
       */
      var foo = function() {}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
      const foo = {bar() {}}
      ",
            r"
      const foo = {/**
       *
       */
      bar() {}}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
      var foo = {bar: function() {}}
      ",
            r"
      var foo = {/**
       *
       */
      bar: function() {}}
      ",
            Some(serde_json::json!([{"require": {"FunctionExpression": true}}])),
            None,
        ),
        (
            r"
        function foo (abc) {}
      ",
            r"
        /**
         *
         */
        function foo (abc) {}
      ",
            Some(serde_json::json!([{"exemptEmptyFunctions": false}])),
            None,
        ),
        (
            r"
        function foo () {
          return true;
        }
      ",
            r"
        /**
         *
         */
        function foo () {
          return true;
        }
      ",
            Some(serde_json::json!([{"exemptEmptyFunctions": false}])),
            None,
        ),
        (
            r"
      class MyClass {
        someProperty: boolean; // Flow type annotation.
      }
      ",
            r"
      /**
       *
       */
      class MyClass {
        someProperty: boolean; // Flow type annotation.
      }
      ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": true, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      e = function () {
      };
      ",
            r"
      /**
       *
       */
      e = function () {
      };
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export class Class {
          test = 1;

          foo() {
              this.test = 2;
          }
      }
      ",
            r"
      /**
       *
       */
      export class Class {
          test = 1;

          /**
           *
           */
          foo() {
              this.test = 2;
          }
      }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      class Dog {
        eat() {

        }
      }
      ",
            r"
      class Dog {
        /**
         *
         */
        eat() {

        }
      }
      ",
            Some(
                serde_json::json!([{"require": {"FunctionDeclaration": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r#"
      const hello = name => {
        document.body.textContent = "Hello, " + name + "!";
      };
      "#,
            r#"
      /**
       *
       */
      const hello = name => {
        document.body.textContent = "Hello, " + name + "!";
      };
      "#,
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      export const loginSuccessAction = (): BaseActionPayload => ({ type: LOGIN_SUCCESSFUL });
      ",
            r"
      /**
       *
       */
      export const loginSuccessAction = (): BaseActionPayload => ({ type: LOGIN_SUCCESSFUL });
      ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      @Entity('users')
      export class User {}
      ",
            r"
      /**
       *
       */
      @Entity('users')
      export class User {}
      ",
            Some(serde_json::json!([{"require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor() {}
        }
      ",
            r"
        /**
         *
         */
        class Foo {
            /**
             *
             */
            constructor() {}
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": false, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor(notEmpty) {}
        }
      ",
            r"
        /**
         *
         */
        class Foo {
            /**
             *
             */
            constructor(notEmpty) {}
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         *
         */
        class Foo {
            constructor() {
                const notEmpty = true;
                return notEmpty;
            }
        }
      ",
            r"
        /**
         *
         */
        class Foo {
            /**
             *
             */
            constructor() {
                const notEmpty = true;
                return notEmpty;
            }
        }
      ",
            Some(
                serde_json::json!([{"exemptEmptyConstructors": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      class Test {
        aFunc() {}
      }
      ",
            r"
      class Test {
        /**
         *
         */
        aFunc() {}
      }
      ",
            Some(
                serde_json::json!([{"checkConstructors": false, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": false, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      class Test {
        aFunc = () => {}
        anotherFunc() {}
      }
      ",
            r"
      class Test {
        /**
         *
         */
        aFunc = () => {}
        /**
         *
         */
        anotherFunc() {}
      }
      ",
            Some(
                serde_json::json!([{"require": {"ArrowFunctionExpression": true, "ClassDeclaration": false, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      requestAnimationFrame(draw)

      function bench() {
      }
      ",
            r"
      requestAnimationFrame(draw)

      /**
       *
       */
      function bench() {
      }
      ",
            None,
            None,
        ),
        (
            r"
      function commandFinished () {
        return new Promise((resolve) => {
          client.on('ev', () => {
            resolve();
          });
        });
      }
      ",
            r"
      /**
       *
       */
      function commandFinished () {
        return new Promise((resolve) => {
          client.on('ev', () => {
            resolve();
          });
        });
      }
      ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": true, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            r#"
      /**
       * TODO: add comment
       */
      function comment () {
        return "comment";
      }
      "#,
            Some(serde_json::json!([{"enableFixer": true, "fixerMessage": " TODO: add comment"}])),
            None,
        ),
        // Reported without a fix, so the output is the input.
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            r#"
      function comment () {
        return "comment";
      }
      "#,
            Some(serde_json::json!([{"enableFixer": false, "fixerMessage": " TODO: add comment"}])),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        function b () {}
      ",
            r"
        /**
         *
         */
        function quux () {
          return 3;
        }

        function b () {}
      ",
            Some(serde_json::json!([{"minLineCount": 2}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        /**
         *
         */
        function myFunction(foo?: string) {}
      ",
            Some(serde_json::json!([{"skipInterveningOverloadedDeclarations": false}])),
            None,
        ),
        (
            r"
        /**
         * Test function without param.
         */
        function myFunction(): void;
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(foo?: string) {}
      ",
            r"
        /**
         * Test function without param.
         */
        function myFunction(): void;
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         *
         */
        function myFunction(foo?: string) {}
      ",
            Some(serde_json::json!([{"skipInterveningOverloadedDeclarations": false}])),
            None,
        ),
    ];

    // eslint-plugin-jsdoc parses this case as a script, where a function may be declared twice.
    let pass_script = vec![(
        r"
      var array = [1,2,3];
      array.forEach(function() {});

      /**
       * @class MyClass
       **/
      function MyClass() {}

      /**
       Function doing something
       */
      function myFunction() {}
      /**
       Function doing something
       */
      var myFunction = function() {};
      /**
       Function doing something
       */
      Object.myFunction = function () {};
      var obj = {
         /**
          *  Function doing something
          **/
          myFunction: function () {} };

      /**
       @func myFunction
       */
      function myFunction() {}
      /**
       @method myFunction
       */
      function myFunction() {}
      /**
       @function myFunction
       */
      function myFunction() {}

      /**
       @func myFunction
       */
      var myFunction = function () {}
      /**
       @method myFunction
       */
      var myFunction = function () {}
      /**
       @function myFunction
       */
      var myFunction = function () {}

      /**
       @func myFunction
       */
      Object.myFunction = function() {}
      /**
       @method myFunction
       */
      Object.myFunction = function() {}
      /**
       @function myFunction
       */
      Object.myFunction = function() {}
      (function(){})();

      var object = {
        /**
         *  @func myFunction - Some function
         */
        myFunction: function() {} }
      var object = {
        /**
         *  @method myFunction - Some function
         */
        myFunction: function() {} }
      var object = {
        /**
         *  @function myFunction - Some function
         */
        myFunction: function() {} }

      var array = [1,2,3];
      array.filter(function() {});
      Object.keys(this.options.rules || {}).forEach(function(name) {}.bind(this));
      var object = { name: 'key'};
      Object.keys(object).forEach(function() {})
    ",
        None,
        None,
    )];

    Tester::new(RequireJsdoc::NAME, RequireJsdoc::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
    Tester::new(RequireJsdoc::NAME, RequireJsdoc::PLUGIN, pass_script, vec![])
        .change_rule_path_extension("js")
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_contexts() {
    use crate::tester::Tester;

    let pass: Vec<(&str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
        const myObject = {
          myProp: true
        };
    ",
            Some(serde_json::json!([{"contexts": []}])),
            None,
        ),
        (
            r"
    /**
     * This example interface is great!
     */
    export interface Example {
      /**
       * My super test string!
       */
      test: string
    }
    ",
            Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * This example interface is great!
     */
    interface Example {
      /**
       * My super test string!
       */
      test: string
    }
    ",
            Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * This example type is great!
     */
    export type Example = {
      /**
       * My super test string!
       */
      test: string
    };
    ",
            Some(serde_json::json!([{"contexts": ["TSTypeAliasDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * This example type is great!
     */
    type Example = {
      /**
       * My super test string!
       */
      test: string
    };
    ",
            Some(serde_json::json!([{"contexts": ["TSTypeAliasDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * This example enum is great!
     */
    export enum Example {
      /**
       * My super test enum!
       */
      test = 123
    }
    ",
            Some(serde_json::json!([{"contexts": ["TSEnumDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * This example enum is great!
     */
    enum Example {
      /**
       * My super test enum!
       */
      test = 123
    }
    ",
            Some(serde_json::json!([{"contexts": ["TSEnumDeclaration"]}])),
            None,
        ),
        (
            r"
    /**
     * Foo interface documentation.
     */
    export interface Foo extends Bar {
      /**
       * baz method documentation.
       */
      baz(): void;

      /**
       * meow method documentation.
       */
      meow(): void;
    }
    ",
            Some(serde_json::json!([{"contexts": ["TSMethodSignature"]}])),
            None,
        ),
        (
            r"
      class Foo {
        get aName () {}
        set aName (val) {}
      }
    ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "checkSetters": false, "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      const obj = {
        get aName () {},
        set aName (val) {}
      }
    ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "checkSetters": false, "contexts": ["Property > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
        set aName (val) {}
      }
    ",
            Some(
                serde_json::json!([{"checkSetters": false, "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
        get aName () {}
      }
    ",
            Some(
                serde_json::json!([{"checkGetters": false, "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
        /**
         *
         */
        set aName (val) {}
      }
    ",
            Some(
                serde_json::json!([{"checkSetters": "no-getter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
        /**
         *
         */
        get aName () {}
      }
    ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
        get aName () {}
        set aName (val) {}
      }
    ",
            Some(
                serde_json::json!([{"checkGetters": false, "checkSetters": "no-getter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
    class Base {
      constructor() {
      }
    }
    ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition"], "exemptEmptyConstructors": true}]),
            ),
            None,
        ),
        (
            r"
    /**
     * This is a text.
     */
    export function a(); // Reports an error
    ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
    const foo = {
      bar: () => {
        // ...
      }
    }
    ",
            Some(
                serde_json::json!([{"contexts": [":not(Property) > ArrowFunctionExpression"], "require": {"ArrowFunctionExpression": false, "ClassDeclaration": true, "ClassExpression": true}}]),
            ),
            None,
        ),
        (
            r"
    /**
     * Entity to represent a user in the system.
     */
    @Entity('users')
    export class User {
    }
    ",
            Some(
                serde_json::json!([{"contexts": ["Decorator"], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        var a = {
          b: 1,
          c: 2
        };
      ",
            Some(
                serde_json::json!([{"contexts": ["ClassDeclaration", {"context": "FunctionDeclaration", "minLineCount": 4}, {"context": "VariableDeclaration", "minLineCount": 5}], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        class A {
          setId(newId: number): void {
            this.id = id;
          }
        }
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "MethodDefinition", "minLineCount": 4}], "require": {"ClassDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r"
      export default {
        created() {
          this.getData();
        },

        beforeUpdate() {},

        watch: {
          someValue(val) {}
        },

        computed: {
          loaded() {},
          selection() {}
        },

        methods: {
          getData(id) {}
        }
      };
      ",
            Some(
                serde_json::json!([{"contexts": ["ExportDefaultDeclaration > ObjectExpression > Property[key.name!=/^(created|beforeUpdate)$/] > FunctionExpression", "ExportDefaultDeclaration > ObjectExpression > Property[key.name!=/^(watch|computed|methods)$/] > ObjectExpression > Property > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Array map function with overload for NonEmptyArray
         * @example
         * const data = [{value: 'value'}] as const;
         * const result1: NonEmptyReadonlyArray<'value'> = arrayMap(data, (value) => value.value); // pick type from data
         * const result2: NonEmptyReadonlyArray<'value'> = arrayMap<'value', typeof data>(data, (value) => value.value); // enforce output type
         * @template Target - The type of the array to map to
         * @template Source - The type of the array to map from
         * @param {Source} data - The array to map
         * @param {MapCallback<Target, Source>} callback - Callback function to map data from the array
         * @returns {AnyArrayType<Target>} Mapped array
         * @since v0.2.0
         */
        export function arrayMap<Target, Source extends NonEmptyArray<unknown> | NonEmptyReadonlyArray<unknown>>(
          data: Source,
          callback: MapCallback<Target, Source>,
        ): NonEmptyArray<Target>;
        export function arrayMap<Target, Source extends Array<unknown>>(data: Source, callback: MapCallback<Target, Source>): Array<Target>;
        export function arrayMap<Target, Source extends AnyArrayType>(data: Source, callback: MapCallback<Target, Source>): AnyArrayType<Target> {
          return data.map(callback);
        }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": false, "skipInterveningOverloadedDeclarations": true}]),
            ),
            None,
        ),
        (
            r"
        export interface A {
          a: string;
          /**
           * Documentation.
           */
          f(): void;
        }

        export class B implements A {
          a = 'abc';
          public f(): void {
            //
          }
        }
      ",
            Some(serde_json::json!([{"contexts": ["MethodDefinition"]}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": true, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        export function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        export function myFunction(): void;
        export function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": true, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        /**
         * JSdoc for foo function
         */
        const foo = autolog(function foo() {
            log.debug('inside foo', 'this is a test helper function')
        })
      ",
            Some(
                serde_json::json!([{"checkAllFunctionExpressions": true, "contexts": ["FunctionDeclaration", "MethodDefinition", "ClassDeclaration", "TSDeclareFunction"], "require": {"FunctionExpression": true}}]),
            ),
            Some(
                serde_json::json!({"settings": {"jsdoc": {"skipInvokedExpressionsForCommentFinding": true}}}),
            ),
        ),
    ];

    let fail: Vec<(&str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
          const myObject = {
            myProp: true
          };
      ",
            Some(serde_json::json!([{"contexts": ["Property"]}])),
            None,
        ),
        (
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        meow(): void;
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSMethodSignature"]}])),
            None,
        ),
        (
            r"
      export type Container = {
        constants?: ObjByString;
        enums?: { [key in string]: TypescriptEnum };
        helpers?: { [key in string]: AnyFunction };
      };
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", {"context": "TSPropertySignature", "inlineCommentBlock": true}]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
          constructor() {}

          bar() {}
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition[key.name!=\"constructor\"]"], "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      class Example extends React.PureComponent {
        componentDidMount() {}

        render() {}

        someOtherMethod () {}
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition:not([key.name=\"componentDidMount\"]):not([key.name=\"render\"])"], "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      function foo(arg: boolean): boolean {
        return arg;
      }

      function bar(arg: true): true;
      function bar(arg: false): false;
      function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction:not(TSDeclareFunction + TSDeclareFunction)", "FunctionDeclaration:not(TSDeclareFunction + FunctionDeclaration)"], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      export function foo(arg: boolean): boolean {
        return arg;
      }

      export function bar(arg: true): true;
      export function bar(arg: false): false;
      export function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"]:not(ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"] + ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"])", "ExportNamedDeclaration[declaration.type=\"FunctionDeclaration\"]:not(ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"] + ExportNamedDeclaration[declaration.type=\"FunctionDeclaration\"])"], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      class Animal {

        #name: string;

        private species: string;

        public color: string;

        @SomeAnnotation('optionalParameter')
        tail: boolean;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"]}])),
            None,
        ),
        (
            r"
      export class MyComponentComponent {
        @Output()
        public changed = new EventEmitter();

        public test = 'test';

        @Input()
        public value = new EventEmitter();
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["PropertyDefinition > Decorator[expression.callee.name=\"Input\"]"]}]),
            ),
            None,
        ),
        (
            r"
        class Foo {
          set aName (val) {}
        }
      ",
            Some(
                serde_json::json!([{"checkSetters": "no-getter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
        class Foo {
          get aName () {}
        }
      ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
        const obj = {
          get aName () {},
        }
      ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "contexts": ["Property > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            Some(
                serde_json::json!([{"contexts": ["any", {"context": "FunctionDeclaration", "inlineCommentBlock": true}], "fixerMessage": "TODO: add comment "}]),
            ),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        var a = {};
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "FunctionDeclaration", "minLineCount": 2}, {"context": "VariableDeclaration", "minLineCount": 2}], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        var a = {
          b: 1,
          c: 2
        };
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "FunctionDeclaration", "minLineCount": 4}, {"context": "VariableDeclaration", "minLineCount": 2}], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        class A {
          setId(newId: number): void {
            this.id = id;
          }
        }
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "MethodDefinition", "minLineCount": 3}], "require": {"ClassDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r"
        export interface A {
          a: string;
        }

        export class B implements A, B {
          a = 'abc';
          public f(): void {
            //
          }
        }
      ",
            Some(serde_json::json!([{"contexts": ["MethodDefinition"]}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(): void;
        /**
         * Function implementation
         * @param foo
         */
        function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": false, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": true, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        const foo = autolog(
            function foo() {
                log.debug('inside foo', 'this is a test helper function')
            },
            { withGovernance: true, withProfiling: true },
        )
      ",
            Some(
                serde_json::json!([{"checkAllFunctionExpressions": true, "contexts": ["FunctionExpression"], "require": {"FunctionExpression": false}}]),
            ),
            None,
        ),
    ];

    let fix: Vec<(&str, &str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
          const myObject = {
            myProp: true
          };
      ",
            r"
          const myObject = {
            /**
             *
             */
            myProp: true
          };
      ",
            Some(serde_json::json!([{"contexts": ["Property"]}])),
            None,
        ),
        (
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        meow(): void;
      }
      ",
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        /**
         *
         */
        meow(): void;
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSMethodSignature"]}])),
            None,
        ),
        (
            r"
      export type Container = {
        constants?: ObjByString;
        enums?: { [key in string]: TypescriptEnum };
        helpers?: { [key in string]: AnyFunction };
      };
      ",
            r"
      /**
       *
       */
      export type Container = {
        /** */
        constants?: ObjByString;
        /** */
        enums?: { [key in string]: TypescriptEnum };
        /** */
        helpers?: { [key in string]: AnyFunction };
      };
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", {"context": "TSPropertySignature", "inlineCommentBlock": true}]}]),
            ),
            None,
        ),
        (
            r"
      class Foo {
          constructor() {}

          bar() {}
      }
      ",
            r"
      /**
       *
       */
      class Foo {
          constructor() {}

          /**
           *
           */
          bar() {}
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition[key.name!=\"constructor\"]"], "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      class Example extends React.PureComponent {
        componentDidMount() {}

        render() {}

        someOtherMethod () {}
      }
      ",
            r"
      /**
       *
       */
      class Example extends React.PureComponent {
        componentDidMount() {}

        render() {}

        /**
         *
         */
        someOtherMethod () {}
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition:not([key.name=\"componentDidMount\"]):not([key.name=\"render\"])"], "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      function foo(arg: boolean): boolean {
        return arg;
      }

      function bar(arg: true): true;
      function bar(arg: false): false;
      function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            r"
      /**
       *
       */
      function foo(arg: boolean): boolean {
        return arg;
      }

      /**
       *
       */
      function bar(arg: true): true;
      function bar(arg: false): false;
      function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction:not(TSDeclareFunction + TSDeclareFunction)", "FunctionDeclaration:not(TSDeclareFunction + FunctionDeclaration)"], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      export function foo(arg: boolean): boolean {
        return arg;
      }

      export function bar(arg: true): true;
      export function bar(arg: false): false;
      export function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            r"
      /**
       *
       */
      export function foo(arg: boolean): boolean {
        return arg;
      }

      /**
       *
       */
      export function bar(arg: true): true;
      export function bar(arg: false): false;
      export function bar(arg: boolean): boolean {
        return arg;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"]:not(ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"] + ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"])", "ExportNamedDeclaration[declaration.type=\"FunctionDeclaration\"]:not(ExportNamedDeclaration[declaration.type=\"TSDeclareFunction\"] + ExportNamedDeclaration[declaration.type=\"FunctionDeclaration\"])"], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
      class Animal {

        #name: string;

        private species: string;

        public color: string;

        @SomeAnnotation('optionalParameter')
        tail: boolean;
      }
      ",
            r"
      class Animal {

        /**
         *
         */
        #name: string;

        /**
         *
         */
        private species: string;

        /**
         *
         */
        public color: string;

        /**
         *
         */
        @SomeAnnotation('optionalParameter')
        tail: boolean;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"]}])),
            None,
        ),
        (
            r"
      export class MyComponentComponent {
        @Output()
        public changed = new EventEmitter();

        public test = 'test';

        @Input()
        public value = new EventEmitter();
      }
      ",
            r"
      export class MyComponentComponent {
        @Output()
        public changed = new EventEmitter();

        public test = 'test';

        /**
         *
         */
        @Input()
        public value = new EventEmitter();
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["PropertyDefinition > Decorator[expression.callee.name=\"Input\"]"]}]),
            ),
            None,
        ),
        (
            r"
        class Foo {
          set aName (val) {}
        }
      ",
            r"
        class Foo {
          /**
           *
           */
          set aName (val) {}
        }
      ",
            Some(
                serde_json::json!([{"checkSetters": "no-getter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
        class Foo {
          get aName () {}
        }
      ",
            r"
        class Foo {
          /**
           *
           */
          get aName () {}
        }
      ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "contexts": ["MethodDefinition > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r"
        const obj = {
          get aName () {},
        }
      ",
            r"
        const obj = {
          /**
           *
           */
          get aName () {},
        }
      ",
            Some(
                serde_json::json!([{"checkGetters": "no-setter", "contexts": ["Property > FunctionExpression"]}]),
            ),
            None,
        ),
        (
            r#"
      function comment () {
        return "comment";
      }
      "#,
            r#"
      /** TODO: add comment */
      function comment () {
        return "comment";
      }
      "#,
            Some(
                serde_json::json!([{"contexts": ["any", {"context": "FunctionDeclaration", "inlineCommentBlock": true}], "fixerMessage": "TODO: add comment "}]),
            ),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        var a = {};
      ",
            r"
        /**
         *
         */
        function quux () {
          return 3;
        }

        var a = {};
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "FunctionDeclaration", "minLineCount": 2}, {"context": "VariableDeclaration", "minLineCount": 2}], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        function quux () {
          return 3;
        }

        var a = {
          b: 1,
          c: 2
        };
      ",
            r"
        function quux () {
          return 3;
        }

        /**
         *
         */
        var a = {
          b: 1,
          c: 2
        };
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "FunctionDeclaration", "minLineCount": 4}, {"context": "VariableDeclaration", "minLineCount": 2}], "require": {"FunctionDeclaration": false}}]),
            ),
            None,
        ),
        (
            r"
        class A {
          setId(newId: number): void {
            this.id = id;
          }
        }
      ",
            r"
        class A {
          /**
           *
           */
          setId(newId: number): void {
            this.id = id;
          }
        }
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "MethodDefinition", "minLineCount": 3}], "require": {"ClassDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r"
        export interface A {
          a: string;
        }

        export class B implements A, B {
          a = 'abc';
          public f(): void {
            //
          }
        }
      ",
            r"
        export interface A {
          a: string;
        }

        export class B implements A, B {
          a = 'abc';
          /**
           *
           */
          public f(): void {
            //
          }
        }
      ",
            Some(serde_json::json!([{"contexts": ["MethodDefinition"]}])),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(): void;
        /**
         * Function implementation
         * @param foo
         */
        function myFunction(foo?: string) {}
      ",
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         *
         */
        function myFunction(): void;
        /**
         * Function implementation
         * @param foo
         */
        function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": false, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         *
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            Some(
                serde_json::json!([{"contexts": ["TSDeclareFunction"], "exemptOverloadedImplementations": true, "skipInterveningOverloadedDeclarations": false}]),
            ),
            None,
        ),
        (
            r"
        const foo = autolog(
            function foo() {
                log.debug('inside foo', 'this is a test helper function')
            },
            { withGovernance: true, withProfiling: true },
        )
      ",
            r"
        const foo = autolog(
            /**
             *
             */
            function foo() {
                log.debug('inside foo', 'this is a test helper function')
            },
            { withGovernance: true, withProfiling: true },
        )
      ",
            Some(
                serde_json::json!([{"checkAllFunctionExpressions": true, "contexts": ["FunctionExpression"], "require": {"FunctionExpression": false}}]),
            ),
            None,
        ),
    ];

    Tester::new(RequireJsdoc::NAME, RequireJsdoc::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("contexts")
        .test_and_snapshot();
}

#[test]
fn test_public_only() {
    use crate::tester::Tester;

    let pass: Vec<(&str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
      interface FooBar {
        fooBar: string;
      }
    ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
      /** This is comment */
      interface FooBar {
        fooBar: string;
      }
    ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
        /** This is comment */
        export class Foo {
          someMethod() {
            interface FooBar {
              fooBar: string;
            }
          }
        }
    ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
        /** This is comment */
        function someFunction() {
          interface FooBar {
            fooBar: string;
          }
        }

    ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
        /** This is comment */
        export function foo() {
          interface bar {
            fooBar: string;
          }
        }
    ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
      const test = {};
      /**
       * test
       */
       test.method = function () {

      }
      module.exports = {
        prop: { prop2: test.method }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
     /**
      *
      */
     function test() {

     }

     module.exports = {
       prop: { prop2: test }
     }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      test = function() {

      }

      module.exports = {
        prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": true, "esm": false, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      test = function() {

      }

      exports.someMethod = {
        prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      const test = () => {

      }

      module.exports = {
      prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      const test = () => {

      }
      module.exports = {
        prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      window.test = function() {

      }

      module.exports = {
      prop: window
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      test = function() {

      }

      /**
       *
       */
      test = function() {

      }

      module.exports = {
      prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      test = function() {

      }

      test = 2;

      module.exports = {
      prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      function test() {

      }

      /**
       *
       */
      test.prototype.method = function() {

      }

      module.exports = {
      prop: { prop2: test }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
    class Test {
      /**
       * Test
       */
      method() {

      }
    }
    module.exports = Test;
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"MethodDefinition": true}}])),
            None,
        ),
        (
            r"
      /**
       *
       */
      export default function quux () {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export default function quux () {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      function quux () {

      }
      export default quux;
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      function quux () {

      }
      export default quux;
    ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export function test() {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export function test() {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      var test = function () {

      }
      var test2 = 2;
      export { test, test2 }
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      var test = function () {

      }
      export { test as test2 }
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export default class A {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      var test = function () {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      let test = function () {

      }
    ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      let test = class {

      }
    ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassExpression": false}}])),
            None,
        ),
        (
            r"
      /**
       *
       */
      let test = class {

      }
    ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassExpression": true}}])),
            None,
        ),
        (
            r"
      export function someMethod() {

      }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": true, "esm": false, "window": false}, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      exports.someMethod = function() {

      }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      function bear() {}
      /**
       *
       */
      function quux () {
      }
      export default quux;
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
    const foo = {...{}};
    function bar() {}
    ",
            Some(
                serde_json::json!([{"exemptEmptyFunctions": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
    const a = {};
    const b = {
      ...a
    };

    export default b;
    ",
            Some(
                serde_json::json!([{"contexts": ["ObjectExpression"], "exemptEmptyFunctions": false, "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
    export default class Test {
      private abc(a) {
        this.a = a;
      }
    }
    ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition > FunctionExpression"], "publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r"
    /**
     * Foo
     */
    export function foo(): void {
      function bar(): void {
        console.log('bar');
      }

      console.log('foo');
    }
",
            Some(serde_json::json!([{"publicOnly": true}])),
            None,
        ),
        (
            r"
        function main () {
          class Utility {
             /**
              *
              */
             mthd() {
                 return false;
             }
           }
         }

         module.exports = main;
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": false, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        function main () {
          const a = class Utility {
             /**
              *
              */
             mthd() {
                 return false;
             }
           }
         }

         module.exports = main;
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": false, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
    export default class Test {
      private abc(a) {
        this.a = a;
      }
    }
    ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export class MyClass {
          #myPrivateMethod(): void { }

          #myPrivateProp = 5;
        }
      ",
            Some(
                serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true, "require": {"MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        class Abc {
          static {
            this.x = '2'
          }
        }
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
        /** Foo here */
        export class Foo {
            /** with string */
            constructor(arg1: string);
            /** with number */
            constructor(arg1: number);

            constructor(arg1: string | number) {
                // implementation
            }
        }
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"MethodDefinition": true}}])),
            None,
        ),
    ];

    let fail: Vec<(&str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            catchJerry(): boolean;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true, "ClassExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            jerry: number;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true, "ClassExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            bar(): string;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            bar: string;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true, "esm": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        meow(): void;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSMethodSignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
          export var test = function () {

          };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function test () {

          }
          export var test2 = test;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"contexts": ["ArrowFunctionExpression"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            Some(serde_json::json!([{"publicOnly": true}])),
            Some(
                serde_json::json!({"settings": {"jsdoc": {"contexts": ["ArrowFunctionExpression"]}}}),
            ),
        ),
        (
            r"
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "ArrowFunctionExpression"}], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
          export let test = class {

          };
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassExpression": true}}])),
            None,
        ),
        (
            r"
        export default function () {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
        export default () => {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      export default (function () {})
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        export default class {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            method: function() {

            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            test: {
              test2: function() {

              }
            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            test: {
              test2: function() {

              }
            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = module.exports = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          /**
          *
          */
          const test = module.exports = function () {

          }

          test.prototype.method = function() {}
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = function () {

          }
          module.exports = {
            test: test
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = () => {

          }
          module.exports = {
            test: test
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        class Test {
            method() {

            }
        }
        module.exports = Test;
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"MethodDefinition": true}}])),
            None,
        ),
        (
            r"
          export default function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export default function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function quux () {

          }
          export default quux;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export function test() {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export function test() {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
          var test2 = 2;
          export { test, test2 }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
          export { test as test2 }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
         export default class A {

         }
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
         export default class A {

         }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          window.test = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function test () {

          }
      ",
            Some(serde_json::json!([{"publicOnly": {"window": true}}])),
            None,
        ),
        (
            r"
        module.exports = function() {

        }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": true, "esm": false, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        export function someMethod() {

        }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      export default class Test {
        constructor(a) {
          this.a = a;
        }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export default class Test {
        constructor(a) {
          this.a = a;
        }
        private abc(a) {
          this.a = a;
        }
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition > FunctionExpression"], "publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r#"
      module.exports.foo = (bar) => {
        return bar + "biz"
      }
      "#,
            Some(
                serde_json::json!([{"publicOnly": false, "require": {"ArrowFunctionExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export enum testEnum {
        A, B
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSEnumDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export interface Test {
        aFunc: () => void;
        aVar: string;
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export type testType = string | number;
      ",
            Some(serde_json::json!([{"contexts": ["TSTypeAliasDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export interface Foo {
          bar: number;
          baz: string;
          quux(): void;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSPropertySignature", "TSMethodSignature"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
      export class InovaAutoCompleteComponent {
        public disabled = false;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        (
            r"
        export default (arg) => arg;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export function outer() {
          function inner() {
              console.log('foo');
          }

          inner();
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export const outer = () => {
          const inner = () => {
              console.log('foo');
          };

          inner();
      };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export class InovaAutoCompleteComponent {
        public disabled = false;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        (
            r"
          /**
          * Some comment.
          */
          export class Component {
              public foo?: number;
          }
      ",
            Some(
                serde_json::json!([{"checkConstructors": false, "contexts": ["PropertyDefinition"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
        /** Alpha of all types */
        export type Alpha = {
          one: string;
          two: number;
        };
      ",
            Some(serde_json::json!([{"contexts": ["TSPropertySignature"], "publicOnly": true}])),
            None,
        ),
        (
            r"
        export type Alpha = {
          one: string;
          two: number;
        };
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", "TSPropertySignature"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
         class Utility {
             /**
              *
              */
             mthd() {
                 return false;
             }
         }

         module.exports = Utility;
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         *
         */
        module.exports = class Utility {
          mthd() {
            return false;
          }
        };
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export class MyClass {

          public myPublicProperty: number = 1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - expected ✅ */

          private myPrivateProp: number = -1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - unexpected ❌ */

          // ...
        }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        (
            r"
        export const Comp = observer(() => <>Hello</>);
      ",
            Some(
                serde_json::json!([{"contexts": ["CallExpression[callee.name=\"observer\"]"], "enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Command options for the login command
         */
        export type LoginOptions = CmdOptions<{
          username?: string;
          password?: string;
        }>;
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", "TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
        type Props = {
          variant: string
        }

        export type { Props as ComponentProps };
      ",
            Some(
                serde_json::json!([{"contexts": ["VariableDeclaration", "TSTypeAliasDeclaration", "TSPropertySignature", "TSInterfaceDeclaration", "TSMethodSignature", "TSEnumDeclaration"], "enableFixer": true, "publicOnly": {"esm": true}, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
    ];

    let fix: Vec<(&str, &str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            catchJerry(): boolean;
          }
      ",
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            /**
             *
             */
            catchJerry(): boolean;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true, "ClassExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            jerry: number;
          }
      ",
            r"
          /** This is comment */
          export interface Foo {
            /** This is comment x2 */
            tom: string;
            /**
             *
             */
            jerry: number;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true, "ClassExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            bar(): string;
          }
      ",
            r"
          /** This is comment */
          export interface Foo {
            /**
             *
             */
            bar(): string;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
          /** This is comment */
          export interface Foo {
            bar: string;
          }
      ",
            r"
          /** This is comment */
          export interface Foo {
            /**
             *
             */
            bar: string;
          }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true, "esm": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        meow(): void;
      }
      ",
            r"
      /**
       * Foo interface documentation.
       */
      export interface Foo extends Bar {
        /**
         * baz method documentation.
         */
        baz(): void;

        /**
         *
         */
        meow(): void;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSMethodSignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
          export var test = function () {

          };
      ",
            r"
          /**
           *
           */
          export var test = function () {

          };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function test () {

          }
          export var test2 = test;
      ",
            r"
          /**
           *
           */
          function test () {

          }
          export var test2 = test;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            r"
          /**
           *
           */
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            r"
          /**
           *
           */
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"contexts": ["ArrowFunctionExpression"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
          export const test = () => {

          };
      ",
            r"
          /**
           *
           */
          export const test = () => {

          };
      ",
            Some(serde_json::json!([{"publicOnly": true}])),
            Some(
                serde_json::json!({"settings": {"jsdoc": {"contexts": ["ArrowFunctionExpression"]}}}),
            ),
        ),
        (
            r"
          export const test = () => {

          };
      ",
            r"
          /**
           *
           */
          export const test = () => {

          };
      ",
            Some(
                serde_json::json!([{"contexts": [{"context": "ArrowFunctionExpression"}], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
          export let test = class {

          };
      ",
            r"
          /**
           *
           */
          export let test = class {

          };
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassExpression": true}}])),
            None,
        ),
        (
            r"
        export default function () {}
      ",
            r"
        /**
         *
         */
        export default function () {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
        export default () => {}
      ",
            r"
        /**
         *
         */
        export default () => {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
      export default (function () {})
      ",
            r"
      /**
       *
       */
      export default (function () {})
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        export default class {}
      ",
            r"
        /**
         *
         */
        export default class {}
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = function quux () {

          }
      ",
            r"
          /**
           *
           */
          module.exports = function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = function quux () {

          }
      ",
            r"
          /**
           *
           */
          module.exports = function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            method: function() {

            }
          }
      ",
            r"
          module.exports = {
            /**
             *
             */
            method: function() {

            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            test: {
              test2: function() {

              }
            }
          }
      ",
            r"
          module.exports = {
            test: {
              /**
               *
               */
              test2: function() {

              }
            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          module.exports = {
            test: {
              test2: function() {

              }
            }
          }
      ",
            r"
          module.exports = {
            test: {
              /**
               *
               */
              test2: function() {

              }
            }
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = module.exports = function () {

          }
      ",
            r"
          /**
           *
           */
          const test = module.exports = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          /**
          *
          */
          const test = module.exports = function () {

          }

          test.prototype.method = function() {}
      ",
            r"
          /**
          *
          */
          const test = module.exports = function () {

          }

          /**
           *
           */
          test.prototype.method = function() {}
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = function () {

          }
          module.exports = {
            test: test
          }
      ",
            r"
          /**
           *
           */
          const test = function () {

          }
          module.exports = {
            test: test
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          const test = () => {

          }
          module.exports = {
            test: test
          }
      ",
            r"
          /**
           *
           */
          const test = () => {

          }
          module.exports = {
            test: test
          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        class Test {
            method() {

            }
        }
        module.exports = Test;
      ",
            r"
        class Test {
            /**
             *
             */
            method() {

            }
        }
        module.exports = Test;
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"MethodDefinition": true}}])),
            None,
        ),
        (
            r"
          export default function quux () {

          }
      ",
            r"
          /**
           *
           */
          export default function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export default function quux () {

          }
      ",
            r"
          /**
           *
           */
          export default function quux () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function quux () {

          }
          export default quux;
      ",
            r"
          /**
           *
           */
          function quux () {

          }
          export default quux;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export function test() {

          }
      ",
            r"
          /**
           *
           */
          export function test() {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          export function test() {

          }
      ",
            r"
          /**
           *
           */
          export function test() {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
          var test2 = 2;
          export { test, test2 }
      ",
            r"
          /**
           *
           */
          var test = function () {

          }
          var test2 = 2;
          export { test, test2 }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
          export { test as test2 }
      ",
            r"
          /**
           *
           */
          var test = function () {

          }
          export { test as test2 }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
         export default class A {

         }
      ",
            r"
         /**
          *
          */
         export default class A {

         }
      ",
            Some(serde_json::json!([{"publicOnly": true, "require": {"ClassDeclaration": true}}])),
            None,
        ),
        (
            r"
         export default class A {

         }
      ",
            r"
         /**
          *
          */
         export default class A {

         }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"ancestorsOnly": true}, "require": {"ClassDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
          var test = function () {

          }
      ",
            r"
          /**
           *
           */
          var test = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          window.test = function () {

          }
      ",
            r"
          /**
           *
           */
          window.test = function () {

          }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"window": true}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
          function test () {

          }
      ",
            r"
          /**
           *
           */
          function test () {

          }
      ",
            Some(serde_json::json!([{"publicOnly": {"window": true}}])),
            None,
        ),
        (
            r"
        module.exports = function() {

        }
      ",
            r"
        /**
         *
         */
        module.exports = function() {

        }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": true, "esm": false, "window": false}, "require": {"FunctionExpression": true}}]),
            ),
            None,
        ),
        (
            r"
        export function someMethod() {

        }
      ",
            r"
        /**
         *
         */
        export function someMethod() {

        }
      ",
            Some(
                serde_json::json!([{"publicOnly": {"cjs": false, "esm": true, "window": false}, "require": {"FunctionDeclaration": true}}]),
            ),
            None,
        ),
        (
            r"
      export default class Test {
        constructor(a) {
          this.a = a;
        }
      }
      ",
            r"
      export default class Test {
        /**
         *
         */
        constructor(a) {
          this.a = a;
        }
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export default class Test {
        constructor(a) {
          this.a = a;
        }
        private abc(a) {
          this.a = a;
        }
      }
      ",
            r"
      export default class Test {
        /**
         *
         */
        constructor(a) {
          this.a = a;
        }
        private abc(a) {
          this.a = a;
        }
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["MethodDefinition > FunctionExpression"], "publicOnly": true, "require": {"ArrowFunctionExpression": false, "ClassDeclaration": false, "ClassExpression": false, "FunctionDeclaration": false, "FunctionExpression": false, "MethodDefinition": false}}]),
            ),
            None,
        ),
        (
            r#"
      module.exports.foo = (bar) => {
        return bar + "biz"
      }
      "#,
            r#"
      /**
       *
       */
      module.exports.foo = (bar) => {
        return bar + "biz"
      }
      "#,
            Some(
                serde_json::json!([{"publicOnly": false, "require": {"ArrowFunctionExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export enum testEnum {
        A, B
      }
      ",
            r"
      /**
       *
       */
      export enum testEnum {
        A, B
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSEnumDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export interface Test {
        aFunc: () => void;
        aVar: string;
      }
      ",
            r"
      /**
       *
       */
      export interface Test {
        aFunc: () => void;
        aVar: string;
      }
      ",
            Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export type testType = string | number;
      ",
            r"
      /**
       *
       */
      export type testType = string | number;
      ",
            Some(serde_json::json!([{"contexts": ["TSTypeAliasDeclaration"], "publicOnly": true}])),
            None,
        ),
        (
            r"
      export interface Foo {
          bar: number;
          baz: string;
          quux(): void;
      }
      ",
            r"
      export interface Foo {
          /**
           *
           */
          bar: number;
          /**
           *
           */
          baz: string;
          /**
           *
           */
          quux(): void;
      }
      ",
            Some(
                serde_json::json!([{"contexts": ["TSPropertySignature", "TSMethodSignature"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
      export class InovaAutoCompleteComponent {
        public disabled = false;
      }
      ",
            r"
      export class InovaAutoCompleteComponent {
        /**
         *
         */
        public disabled = false;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        (
            r"
        export default (arg) => arg;
      ",
            r"
        /**
         *
         */
        export default (arg) => arg;
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export function outer() {
          function inner() {
              console.log('foo');
          }

          inner();
      }
      ",
            r"
      /**
       *
       */
      export function outer() {
          function inner() {
              console.log('foo');
          }

          inner();
      }
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      export const outer = () => {
          const inner = () => {
              console.log('foo');
          };

          inner();
      };
      ",
            r"
      /**
       *
       */
      export const outer = () => {
          const inner = () => {
              console.log('foo');
          };

          inner();
      };
      ",
            Some(
                serde_json::json!([{"publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
      /**
       *
       */
      export class InovaAutoCompleteComponent {
        public disabled = false;
      }
      ",
            r"
      /**
       *
       */
      export class InovaAutoCompleteComponent {
        /**
         *
         */
        public disabled = false;
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        (
            r"
          /**
          * Some comment.
          */
          export class Component {
              public foo?: number;
          }
      ",
            r"
          /**
          * Some comment.
          */
          export class Component {
              /**
               *
               */
              public foo?: number;
          }
      ",
            Some(
                serde_json::json!([{"checkConstructors": false, "contexts": ["PropertyDefinition"], "publicOnly": true}]),
            ),
            None,
        ),
        (
            r"
        /** Alpha of all types */
        export type Alpha = {
          one: string;
          two: number;
        };
      ",
            r"
        /** Alpha of all types */
        export type Alpha = {
          /**
           *
           */
          one: string;
          /**
           *
           */
          two: number;
        };
      ",
            Some(serde_json::json!([{"contexts": ["TSPropertySignature"], "publicOnly": true}])),
            None,
        ),
        (
            r"
        export type Alpha = {
          one: string;
          two: number;
        };
      ",
            r"
        /**
         *
         */
        export type Alpha = {
          /**
           *
           */
          one: string;
          /**
           *
           */
          two: number;
        };
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", "TSPropertySignature"], "publicOnly": true}]),
            ),
            None,
        ),
        // Reported without a fix, so the output is the input.
        (
            r"
         class Utility {
             /**
              *
              */
             mthd() {
                 return false;
             }
         }

         module.exports = Utility;
      ",
            r"
         class Utility {
             /**
              *
              */
             mthd() {
                 return false;
             }
         }

         module.exports = Utility;
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        // Reported without a fix, so the output is the input.
        (
            r"
        /**
         *
         */
        module.exports = class Utility {
          mthd() {
            return false;
          }
        };
      ",
            r"
        /**
         *
         */
        module.exports = class Utility {
          mthd() {
            return false;
          }
        };
      ",
            Some(
                serde_json::json!([{"enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        export class MyClass {

          public myPublicProperty: number = 1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - expected ✅ */

          private myPrivateProp: number = -1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - unexpected ❌ */

          // ...
        }
      ",
            r"
        export class MyClass {

          /**
           *
           */
          public myPublicProperty: number = 1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - expected ✅ */

          private myPrivateProp: number = -1;
              /* ^ Missing JSDoc comment. eslint(jsdoc/require-jsdoc) - unexpected ❌ */

          // ...
        }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"], "publicOnly": true}])),
            None,
        ),
        // Reported without a fix, so the output is the input.
        (
            r"
        export const Comp = observer(() => <>Hello</>);
      ",
            r"
        export const Comp = observer(() => <>Hello</>);
      ",
            Some(
                serde_json::json!([{"contexts": ["CallExpression[callee.name=\"observer\"]"], "enableFixer": false, "publicOnly": true, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
        (
            r"
        /**
         * Command options for the login command
         */
        export type LoginOptions = CmdOptions<{
          username?: string;
          password?: string;
        }>;
      ",
            r"
        /**
         * Command options for the login command
         */
        export type LoginOptions = CmdOptions<{
          /**
           *
           */
          username?: string;
          /**
           *
           */
          password?: string;
        }>;
      ",
            Some(
                serde_json::json!([{"contexts": ["TSTypeAliasDeclaration", "TSInterfaceDeclaration", "TSMethodSignature", "TSPropertySignature"], "publicOnly": {"ancestorsOnly": true}}]),
            ),
            None,
        ),
        (
            r"
        type Props = {
          variant: string
        }

        export type { Props as ComponentProps };
      ",
            r"
        /**
         *
         */
        type Props = {
          variant: string
        }

        export type { Props as ComponentProps };
      ",
            Some(
                serde_json::json!([{"contexts": ["VariableDeclaration", "TSTypeAliasDeclaration", "TSPropertySignature", "TSInterfaceDeclaration", "TSMethodSignature", "TSEnumDeclaration"], "enableFixer": true, "publicOnly": {"esm": true}, "require": {"ArrowFunctionExpression": true, "ClassDeclaration": true, "ClassExpression": true, "FunctionDeclaration": true, "FunctionExpression": true, "MethodDefinition": true}}]),
            ),
            None,
        ),
    ];

    Tester::new(RequireJsdoc::NAME, RequireJsdoc::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("public_only")
        .test_and_snapshot();
}
