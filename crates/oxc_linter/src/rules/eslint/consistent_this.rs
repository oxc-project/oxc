use crate::{
    AstNode,
    context::LintContext,
    rule::{Rule, TupleRuleConfig},
};
use oxc_ast::{
    AstKind,
    ast::{AssignmentTarget, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::scope::ScopeId;
use schemars::{
    JsonSchema, SchemaGenerator,
    schema::{ArrayValidation, InstanceType, Metadata, Schema, SchemaObject},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use smallvec::{SmallVec, smallvec};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConsistentThis(Box<SmallVec<[String; 1]>>);

impl Default for ConsistentThis {
    fn default() -> Self {
        Self(Box::new(smallvec!["that".to_string()]))
    }
}

impl JsonSchema for ConsistentThis {
    fn schema_name() -> String {
        "ConsistentThis".to_string()
    }

    fn json_schema(r#gen: &mut SchemaGenerator) -> Schema {
        let mut alias = r#gen.subschema_for::<String>().into_object();
        alias.string().min_length = Some(1);
        Schema::Object(SchemaObject {
            metadata: Some(Box::new(Metadata {
                description: Some(
                    "List distinct, nonempty alias names after the severity. An empty list uses `that`.".into(),
                ),
                ..Default::default()
            })),
            instance_type: Some(InstanceType::Array.into()),
            array: Some(Box::new(ArrayValidation {
                // `uniqueItems` would include the severity, rejecting e.g. ["warn", "warn"].
                additional_items: Some(Box::new(alias.into())),
                ..Default::default()
            })),
            ..Default::default()
        })
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces consistent names for variables that capture `this`. The default
    /// alias is `that`. Supply one or more names to replace the default.
    ///
    /// ### Why is this bad?
    ///
    /// Using the same name for a captured receiver and unrelated values makes
    /// it hard to tell which object a callback accesses.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// const context = this;
    /// const that = other;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// const that = this;
    /// const context = other;
    /// ```
    ConsistentThis,
    eslint,
    style,
    config = ConsistentThis,
    version = "next",
    short_description = "Enforce consistent names for aliases of `this`.",
);

impl Rule for ConsistentThis {
    fn from_configuration(value: Value) -> Result<Self, serde_json::Error> {
        let config = serde_json::from_value::<TupleRuleConfig<Self>>(value)?.into_inner();
        for (i, alias) in config.0.iter().enumerate() {
            if alias.is_empty() || config.0[..i].contains(alias) {
                return Err(serde::de::Error::custom("Aliases must be non-empty and unique"));
            }
        }
        Ok(config)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Program(_) => self.check_scope(ctx.scoping().root_scope_id(), ctx),
            AstKind::Function(func) => self.check_scope(func.scope_id(), ctx),
            AstKind::VariableDeclarator(decl) => {
                if let Some(id) = decl.id.get_binding_identifier()
                    && let Some(init) = &decl.init
                {
                    self.check_assignment(id.name.as_str(), init, true, id.span, ctx);
                }
            }
            AstKind::AssignmentExpression(expr) => {
                if let AssignmentTarget::AssignmentTargetIdentifier(id) = &expr.left {
                    self.check_assignment(
                        id.name.as_str(),
                        &expr.right,
                        expr.operator.is_assign(),
                        id.span,
                        ctx,
                    );
                }
            }
            _ => {}
        }
    }
}

impl ConsistentThis {
    fn check_assignment(
        &self,
        name: &str,
        value: &Expression,
        plain: bool,
        span: Span,
        ctx: &LintContext,
    ) {
        let is_this = matches!(value.get_inner_expression(), Expression::ThisExpression(_));
        if self.0.iter().any(|alias| alias == name) {
            if !plain || !is_this {
                ctx.diagnostic(bad_assignment(name, span));
            }
        } else if is_this {
            ctx.diagnostic(
                OxcDiagnostic::warn(format!("Unexpected alias `{name}` for `this`."))
                    .with_help(format!("Use `{}` to capture `this`.", self.0[0]))
                    .with_label(span),
            );
        }
    }

    fn check_scope(&self, scope: ScopeId, ctx: &LintContext) {
        let scoping = ctx.scoping();
        for alias in self.0.iter() {
            let Some(symbol) = scoping.get_binding(scope, alias.as_str().into()) else { continue };
            if !scoping.has_runtime_declaration(symbol) {
                continue;
            }
            let initialized = |id| matches!(ctx.nodes().kind(id), AstKind::VariableDeclarator(decl) if decl.init.is_some());
            let redeclarations = scoping.symbol_redeclarations(symbol);
            if initialized(scoping.symbol_declaration(symbol))
                || redeclarations.iter().any(|rd| initialized(rd.declaration))
            {
                continue;
            }
            if scoping.get_resolved_references(symbol).any(|reference| {
                reference.is_write() && reference.scope_id() == scope
                    && matches!(ctx.nodes().parent_kind(reference.node_id()), AstKind::AssignmentExpression(expr)
                        if expr.operator.is_assign() && matches!(expr.right.get_inner_expression(), Expression::ThisExpression(_)))
            }) {
                continue;
            }
            if redeclarations.is_empty() {
                ctx.diagnostic(bad_assignment(alias, scoping.symbol_span(symbol)));
            } else {
                for rd in redeclarations.iter().filter(|rd| rd.flags.is_runtime_declaration()) {
                    ctx.diagnostic(bad_assignment(alias, rd.span));
                }
            }
        }
    }
}

fn bad_assignment(name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Alias `{name}` must be assigned to `this`."))
        .with_help("Assign `this` to the alias or choose another variable name.")
        .with_label(span)
}
#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("var foo = 42, that = this", None),
        ("var foo = 42, self = this", Some(serde_json::json!(["self"]))),
        ("var self = 42", Some(serde_json::json!(["that"]))),
        ("var self", Some(serde_json::json!(["that"]))),
        ("var self; self = this", Some(serde_json::json!(["self"]))),
        ("var foo, self; self = this", Some(serde_json::json!(["self"]))),
        ("var foo, self; foo = 42; self = this", Some(serde_json::json!(["self"]))),
        ("self = 42", Some(serde_json::json!(["that"]))),
        ("var foo = {}; foo.bar = this", Some(serde_json::json!(["self"]))),
        ("var self = this; var vm = this;", Some(serde_json::json!(["self", "vm"]))),
        ("var {foo, bar} = this", None),
        ("({foo, bar} = this)", None),
        ("var [foo, bar] = this", None),
        ("[foo, bar] = this", None),
        ("function f() { var that; that = (this); }", None),
        ("var that; var that = this;", None),
        ("var that = this; function f() { var that = this; }", None),
        ("interface that {}", None),
        ("type that = { x: number };", None),
        ("declare const that: unknown;", None),
        ("const that = this as object;", None),
        ("let that; that = this!;", None),
        ("function f() { const that = this satisfies object; }", None),
    ];

    let fail = vec![
        ("var context = this", None),
        ("var that = this", Some(serde_json::json!(["self"]))),
        ("var foo = 42, self = this", Some(serde_json::json!(["that"]))),
        ("var self = 42", Some(serde_json::json!(["self"]))),
        ("var self", Some(serde_json::json!(["self"]))),
        ("var self; self = 42", Some(serde_json::json!(["self"]))),
        ("context = this", Some(serde_json::json!(["that"]))),
        ("that = this", Some(serde_json::json!(["self"]))),
        ("self = this", Some(serde_json::json!(["that"]))),
        ("self += this", Some(serde_json::json!(["self"]))),
        ("var self; (function() { self = this; }())", Some(serde_json::json!(["self"]))),
        ("function f() { var that; }", None),
        ("var that; if (ok) { that = this; }", None),
        ("const other = (this);", None),
        ("var that = this; that ||= this;", None),
        ("const other = this as object;", None),
        ("interface that {} let that;", None),
    ];

    Tester::new(ConsistentThis::NAME, ConsistentThis::PLUGIN, pass, fail).test_and_snapshot();
}

#[test]
fn alias_schema() {
    let array = schemars::schema_for!(ConsistentThis).schema.array.unwrap();
    assert_eq!(array.unique_items, None);
    let alias = array.additional_items.unwrap().into_object();
    assert_eq!(alias.string.unwrap().min_length, Some(1));
    assert!(ConsistentThis::from_configuration(serde_json::json!(["warn"])).is_ok());
    for invalid in [serde_json::json!([""]), serde_json::json!(["ctx", "ctx"])] {
        assert!(ConsistentThis::from_configuration(invalid).is_err());
    }
}
