use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use oxc_ast::{
    AstKind,
    ast::{
        AssignmentOperator, AssignmentTarget, AssignmentTargetProperty, BindingIdentifier,
        BindingPattern, ClassElement, Expression, MethodDefinitionKind, NewExpression, PropertyKey,
        TSAccessibility, TSType, TSTypeName, TSTypeQueryExprName,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{AstNode, NodeId, Semantic};
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    class::{ElementId, ElementKind},
    symbol::SymbolId,
};

use crate::{context::LintContext, rule::Rule};

fn no_unused_private_class_members_diagnostic(
    name: impl std::fmt::Display,
    span: Span,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("'{name}' is defined but never used."))
        .with_help("Remove the declaration or use it in the code.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoUnusedPrivateClassMembers;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow unused private class members.
    ///
    /// ### Why is this bad?
    ///
    /// Private class members that are declared and not used anywhere in the code are most likely an error due to incomplete refactoring. Such class members take up space in the code and can lead to confusion by readers.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// class A {
    ///		#unusedMember = 5;
    ///	}
    ///
    ///	class B {
    ///			#usedOnlyInWrite = 5;
    ///			method() {
    ///					this.#usedOnlyInWrite = 42;
    ///			}
    ///	}
    ///
    ///	class C {
    ///			#usedOnlyToUpdateItself = 5;
    ///			method() {
    ///					this.#usedOnlyToUpdateItself++;
    ///			}
    ///	}
    ///
    ///	class D {
    ///			#unusedMethod() {}
    ///	}
    ///
    ///	class E {
    ///			get #unusedAccessor() {}
    ///			set #unusedAccessor(value) {}
    ///	}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// class A {
    ///		#usedMember = 42;
    ///		method() {
    ///				return this.#usedMember;
    ///		}
    ///	}
    ///
    ///	class B {
    ///			#usedMethod() {
    ///					return 42;
    ///			}
    ///			anotherMethod() {
    ///					return this.#usedMethod();
    ///			}
    ///	}
    ///
    ///	class C {
    ///			get #usedAccessor() {}
    ///			set #usedAccessor(value) {}
    ///
    ///			method() {
    ///					this.#usedAccessor = 42;
    ///			}
    ///	}
    /// ```
    NoUnusedPrivateClassMembers,
    eslint,
    correctness,
    recommended,
    pending,
    version = "0.1.1",
    short_description = "Disallow unused private class members.",
);

impl Rule for NoUnusedPrivateClassMembers {
    fn run_once<'a>(&self, ctx: &LintContext<'a>) {
        let is_typescript = ctx.source_type().is_typescript();
        let mut members = TsPrivateMembers::default();
        let mut classes_to_scan: Vec<(NodeId, Span)> = Vec::new();

        ctx.classes().iter_enumerated().for_each(|(class_id, class_node_id)| {
            let AstKind::Class(class) = ctx.nodes().kind(*class_node_id) else { return };
            let class_symbol = class.id.as_ref().map(BindingIdentifier::symbol_id);
            let prev_member_count = members.list.len();
            let mut push = |name: &'a str, span: Span, is_property: bool, is_static: bool| {
                members.push(TsPrivateMember {
                    class_node_id: *class_node_id,
                    class_symbol,
                    class_span: class.span,
                    name,
                    span,
                    is_property,
                    is_static,
                    used: false,
                });
            };
            // The class table holds one element per named property, accessor and non-constructor
            // method, in source order; `element_index` tracks the current element's id.
            let mut element_index = 0;
            for element in &class.body.body {
                let (key, accessibility, kind, is_static) = match element {
                    ClassElement::PropertyDefinition(def) => {
                        (&def.key, def.accessibility, ElementKind::Property, def.r#static)
                    }
                    ClassElement::AccessorProperty(def) => {
                        (&def.key, def.accessibility, ElementKind::Accessor, def.r#static)
                    }
                    ClassElement::MethodDefinition(def) => {
                        if def.kind == MethodDefinitionKind::Constructor {
                            if is_typescript {
                                for param in &def.value.params.items {
                                    if param.accessibility == Some(TSAccessibility::Private)
                                        && let BindingPattern::BindingIdentifier(id) =
                                            &param.pattern
                                    {
                                        push(id.name.as_str(), param.span, true, false);
                                    }
                                }
                            }
                            continue;
                        }
                        if def.value.is_typescript_syntax() {
                            continue;
                        }
                        (&def.key, def.accessibility, ElementKind::Method, def.r#static)
                    }
                    _ => continue,
                };
                if key.name().is_none() {
                    continue;
                }
                let element_id = ElementId::from_usize(element_index);
                element_index += 1;

                if key.is_private_identifier() {
                    if kind == ElementKind::Accessor {
                        continue;
                    }
                    let element = &ctx.classes().elements[class_id][element_id];
                    if !ctx.classes().iter_private_identifiers(class_id).any(|ident| {
                        // If the element is a property, it must be read.
                        (!element.kind.is_property()
                            || is_read(ctx.nodes().parent_node(ident.id), ctx.semantic()))
                            && ident.element_ids.contains(&element_id)
                    }) {
                        ctx.diagnostic(no_unused_private_class_members_diagnostic(
                            element.name.display(),
                            element.span,
                        ));
                    }
                } else if accessibility == Some(TSAccessibility::Private)
                    && let Some(name) = static_key_name(key)
                {
                    push(name, key.span(), kind == ElementKind::Property, is_static);
                }
            }

            if members.list.len() > prev_member_count
                && !classes_to_scan
                    .last()
                    .is_some_and(|&(_, span)| span.contains_inclusive(class.span))
            {
                while classes_to_scan
                    .last()
                    .is_some_and(|&(_, span)| class.span.contains_inclusive(span))
                {
                    classes_to_scan.pop();
                }
                classes_to_scan.push((*class_node_id, class.span));
            }
        });

        if members.list.is_empty() {
            return;
        }

        // Nodes are numbered in pre-order, so a class's descendants directly follow it.
        'scan: for (class_node_id, class_span) in classes_to_scan {
            for node in ctx.nodes().iter().skip(class_node_id.index() + 1) {
                if node.span().start >= class_span.end {
                    break;
                }
                scan_node(ctx, &mut members, node);
                if members.remaining_unused == 0 {
                    break 'scan;
                }
            }
        }

        for member in members.list.iter().filter(|m| !m.used) {
            ctx.diagnostic(no_unused_private_class_members_diagnostic(member.name, member.span));
        }
    }

    fn should_run(&self, ctx: &crate::context::ContextHost) -> bool {
        ctx.semantic().classes().len() > 0
    }
}

struct TsPrivateMember<'a> {
    class_node_id: NodeId,
    class_symbol: Option<SymbolId>,
    class_span: Span,
    name: &'a str,
    span: Span,
    is_property: bool,
    is_static: bool,
    used: bool,
}

/// Collected members plus an index by name, so accesses to unrelated names are rejected cheaply.
#[derive(Default)]
struct TsPrivateMembers<'a> {
    list: Vec<TsPrivateMember<'a>>,
    by_name: FxHashMap<&'a str, SmallVec<usize, 2>>,
    remaining_unused: usize,
}

impl<'a> TsPrivateMembers<'a> {
    /// Adds a member unless the same class already has one with that name and staticness,
    /// as with a getter/setter pair.
    fn push(&mut self, member: TsPrivateMember<'a>) {
        let indices = self.by_name.entry(member.name).or_default();
        if indices.iter().any(|&i| {
            let m = &self.list[i];
            m.class_node_id == member.class_node_id && m.is_static == member.is_static
        }) {
            return;
        }
        indices.push(self.list.len());
        self.list.push(member);
        self.remaining_unused += 1;
    }
}

fn scan_node<'a>(ctx: &LintContext<'a>, members: &mut TsPrivateMembers<'a>, node: &AstNode<'a>) {
    match node.kind() {
        AstKind::StaticMemberExpression(member) => {
            mark_used(ctx, members, node, &member.object, member.property.name.as_str(), true);
        }
        AstKind::ComputedMemberExpression(member) => {
            if let Expression::StringLiteral(lit) = member.expression.without_parentheses()
                && let Some(name) = lit.value.as_str()
            {
                mark_used(ctx, members, node, &member.object, name, true);
            }
        }
        AstKind::VariableDeclarator(decl) => {
            if let Some(init) = &decl.init {
                mark_pattern_used(ctx, members, node, &decl.id, init);
            }
        }
        AstKind::FormalParameter(param) => {
            if let Some(init) = &param.initializer {
                mark_pattern_used(ctx, members, node, &param.pattern, init);
            }
        }
        AstKind::AssignmentPattern(pattern) => {
            mark_pattern_used(ctx, members, node, &pattern.left, &pattern.right);
        }
        AstKind::AssignmentExpression(assign) => {
            if let AssignmentTarget::ObjectAssignmentTarget(target) = &assign.left {
                for prop in &target.properties {
                    let name = match prop {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                            Some(p.binding.name.as_str())
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                            static_key_name(&p.name)
                        }
                    };
                    if let Some(name) = name {
                        mark_used(ctx, members, node, &assign.right, name, false);
                    }
                }
            }
        }
        _ => {}
    }
}

fn mark_pattern_used<'a>(
    ctx: &LintContext<'a>,
    members: &mut TsPrivateMembers<'a>,
    node: &AstNode<'a>,
    pattern: &BindingPattern<'a>,
    source: &Expression<'a>,
) {
    let BindingPattern::ObjectPattern(pattern) = pattern else { return };
    for prop in &pattern.properties {
        if let Some(name) = static_key_name(&prop.key) {
            mark_used(ctx, members, node, source, name, false);
        }
    }
}

fn static_key_name<'a>(key: &PropertyKey<'a>) -> Option<&'a str> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.as_str()),
        PropertyKey::StaticStringLiteral(lit) => lit.value.as_str(),
        _ => None,
    }
}

fn mark_used<'a>(
    ctx: &LintContext<'a>,
    members: &mut TsPrivateMembers<'a>,
    node: &AstNode<'a>,
    object: &Expression<'a>,
    name: &'a str,
    check_read: bool,
) {
    let node_span = node.span();
    let in_scope: SmallVec<usize, 2> = members
        .by_name
        .get(name)
        .into_iter()
        .flat_map(|candidates| candidates.iter().copied())
        .filter(|&i| members.list[i].class_span.contains_inclusive(node_span))
        .collect();
    if in_scope.is_empty() {
        return;
    }
    match resolve_receiver(ctx, object, node.id()) {
        Resolution::Receiver(receiver) => {
            let Some(&index) = in_scope.iter().find(|&&i| receiver.matches(&members.list[i]))
            else {
                return;
            };
            if check_read && members.list[index].is_property && !is_read(node, ctx.semantic()) {
                return;
            }
            members.list[index].used = true;
            members.remaining_unused -= 1;
            remove_candidate(members, name, index);
        }
        Resolution::Inferred => {
            // The receiver's type is inferred from an expression the rule cannot resolve, so it
            // may be an instance of any class in scope. Treat the access as a use, as
            // TypeScript's type checker would, rather than report a false positive.
            let is_read = !check_read || is_read(node, ctx.semantic());
            for &index in &in_scope {
                if !is_read && members.list[index].is_property {
                    continue;
                }
                members.list[index].used = true;
                members.remaining_unused -= 1;
                remove_candidate(members, name, index);
            }
        }
        Resolution::Foreign => {}
    }
}

fn remove_candidate(members: &mut TsPrivateMembers<'_>, name: &str, index: usize) {
    if let Some(candidates) = members.by_name.get_mut(name)
        && let Some(pos) = candidates.iter().position(|&i| i == index)
    {
        candidates.swap_remove(pos);
        if candidates.is_empty() {
            members.by_name.remove(name);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Receiver {
    ClassNode { class_node_id: NodeId, is_static: bool },
    ClassSymbol { symbol_id: SymbolId, is_static: bool },
}

impl Receiver {
    fn matches(self, member: &TsPrivateMember<'_>) -> bool {
        match self {
            Self::ClassNode { class_node_id, is_static } => {
                member.class_node_id == class_node_id && member.is_static == is_static
            }
            Self::ClassSymbol { symbol_id, is_static } => {
                member.class_symbol == Some(symbol_id) && member.is_static == is_static
            }
        }
    }
}

/// Resolves the lexical `this` at `node_id` to the class that owns it and whether it is the class
/// constructor (static context). Arrow functions keep the outer `this`; any other function that is
/// not a class method has its own `this`, so `None` is returned.
fn resolve_this(ctx: &LintContext<'_>, node_id: NodeId) -> Option<(NodeId, bool)> {
    let mut is_static = None;
    let mut previous_is_method_value = false;
    for ancestor in ctx.nodes().ancestors(node_id) {
        match ancestor.kind() {
            AstKind::Function(_) => {
                let parent = ctx.nodes().parent_kind(ancestor.id());
                if !matches!(parent, AstKind::MethodDefinition(_)) {
                    return None;
                }
                previous_is_method_value = true;
            }
            AstKind::StaticBlock(_) => is_static = Some(true),
            AstKind::PropertyDefinition(def) => is_static = Some(def.r#static),
            AstKind::AccessorProperty(def) => is_static = Some(def.r#static),
            AstKind::MethodDefinition(def) if previous_is_method_value => {
                is_static = Some(def.r#static);
            }
            AstKind::Class(_) => return is_static.map(|is_static| (ancestor.id(), is_static)),
            _ => {}
        }
    }
    None
}

/// Result of resolving a member expression's receiver.
#[derive(Clone, Copy)]
enum Resolution {
    /// The receiver is an instance of, or the constructor of, a known class.
    Receiver(Receiver),
    /// The receiver's type is inferred from an expression the rule cannot resolve, so it may be
    /// an instance of any class, including the one owning the accessed member.
    Inferred,
    /// The receiver cannot be an instance of the class owning the accessed member.
    Foreign,
}

/// Resolves `expr` to the target class (by AST node for `this`, or by class symbol) and whether
/// it refers to the class constructor (static) or an instance. Receivers whose type TypeScript
/// infers from an expression the rule cannot resolve resolve to [`Resolution::Inferred`].
fn resolve_receiver<'a>(
    ctx: &LintContext<'a>,
    expr: &Expression<'a>,
    node_id: NodeId,
) -> Resolution {
    // Type assertions narrow the receiver to the asserted type (`satisfies` does not).
    let mut expr = expr;
    while let Expression::ParenthesizedExpression(paren) = expr {
        expr = &paren.expression;
    }
    if let Some(ty) = asserted_type(expr) {
        return annotation_receiver(ctx, ty);
    }
    match expr.get_inner_expression() {
        Expression::ThisExpression(_) => {
            let Some((class_node_id, is_static)) = resolve_this(ctx, node_id) else {
                return Resolution::Foreign;
            };
            Resolution::Receiver(Receiver::ClassNode { class_node_id, is_static })
        }
        Expression::NewExpression(new_expr) => match new_class_symbol(ctx, new_expr) {
            Some(symbol_id) => {
                Resolution::Receiver(Receiver::ClassSymbol { symbol_id, is_static: false })
            }
            // The class is only known as `new`'s callee, which is not syntactically resolvable.
            None => Resolution::Inferred,
        },
        Expression::Identifier(ident) => {
            let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id()
            else {
                return Resolution::Foreign;
            };
            if ctx.scoping().symbol_flags(symbol_id).is_class() {
                return Resolution::Receiver(Receiver::ClassSymbol { symbol_id, is_static: true });
            }
            resolve_local(ctx, symbol_id, MAX_ALIAS_DEPTH)
        }
        expr => inferred_resolution(expr),
    }
}

/// Maximum number of alias hops followed when resolving a local's initializer.
const MAX_ALIAS_DEPTH: u8 = 16;

/// Resolves a local variable or parameter to a class receiver, following identifier alias chains
/// (`const a = b; const c = a;`) with a bounded depth to guard against cycles.
fn resolve_local(ctx: &LintContext<'_>, symbol_id: SymbolId, depth: u8) -> Resolution {
    if depth == 0 {
        return Resolution::Foreign;
    }
    let decl_id = ctx.scoping().symbol_declaration(symbol_id);
    match ctx.nodes().kind(decl_id) {
        AstKind::VariableDeclarator(d) => {
            if matches!(
                d.init.as_ref().map(Expression::get_inner_expression),
                Some(Expression::ThisExpression(_))
            ) {
                return match resolve_this(ctx, decl_id) {
                    Some((class_node_id, is_static)) => {
                        Resolution::Receiver(Receiver::ClassNode { class_node_id, is_static })
                    }
                    None => Resolution::Foreign,
                };
            }
            if let Some(ty) = &d.type_annotation {
                return annotation_receiver(ctx, &ty.type_annotation);
            }
            match &d.init {
                Some(init) => resolve_initializer(ctx, init, symbol_id, depth),
                None => for_of_receiver(ctx, decl_id, symbol_id, depth),
            }
        }
        AstKind::FormalParameter(p) => {
            if let Some(ty) = &p.type_annotation {
                return annotation_receiver(ctx, &ty.type_annotation);
            }
            match &p.initializer {
                Some(init) => resolve_initializer(ctx, init, symbol_id, depth),
                None => Resolution::Foreign,
            }
        }
        _ => Resolution::Foreign,
    }
}

/// Resolves the receiver implied by a `for (const f of ...)`: the loop variable's type is
/// inferred from the iterated expression. `for (... in ...)` iterates string keys.
fn for_of_receiver(
    ctx: &LintContext<'_>,
    decl_id: NodeId,
    current: SymbolId,
    depth: u8,
) -> Resolution {
    let mut ancestor = ctx.nodes().parent_node(decl_id);
    loop {
        match ancestor.kind() {
            AstKind::VariableDeclaration(_) => ancestor = ctx.nodes().parent_node(ancestor.id()),
            AstKind::ForOfStatement(s) => {
                return resolve_initializer(ctx, &s.right, current, depth);
            }
            _ => return Resolution::Foreign,
        }
    }
}

/// Resolves the receiver implied by a local's or parameter's initializer.
fn resolve_initializer(
    ctx: &LintContext<'_>,
    init: &Expression<'_>,
    current: SymbolId,
    depth: u8,
) -> Resolution {
    if let Some(ty) = asserted_type(init) {
        return annotation_receiver(ctx, ty);
    }
    match init.get_inner_expression() {
        Expression::Identifier(id) => {
            let Some(next) = ctx.scoping().get_reference(id.reference_id()).symbol_id() else {
                return Resolution::Foreign;
            };
            if next == current {
                // `const a = a` self-reference.
                return Resolution::Foreign;
            }
            if ctx.scoping().symbol_flags(next).is_class() {
                // `const Alias = Foo` aliases the constructor.
                return Resolution::Receiver(Receiver::ClassSymbol {
                    symbol_id: next,
                    is_static: true,
                });
            }
            resolve_local(ctx, next, depth - 1)
        }
        Expression::NewExpression(new_expr) => match new_class_symbol(ctx, new_expr) {
            Some(symbol_id) => {
                Resolution::Receiver(Receiver::ClassSymbol { symbol_id, is_static: false })
            }
            None => Resolution::Inferred,
        },
        expr => inferred_resolution(expr),
    }
}

/// Returns the type a type assertion (`x as Foo`, `<Foo>x`) narrows to. `satisfies` does not
/// change the expression's type, so it is excluded.
fn asserted_type<'a>(expr: &'a Expression<'a>) -> Option<&'a TSType<'a>> {
    match expr {
        Expression::TSAsExpression(e) => Some(&e.type_annotation),
        Expression::TSTypeAssertion(e) => Some(&e.type_annotation),
        _ => None,
    }
}

/// Resolves a type annotation to a receiver. Annotations that do not resolve to a class
/// (`string`, `unknown`, an unrelated class, ...) mean the receiver is foreign.
fn annotation_receiver(ctx: &LintContext<'_>, ty: &TSType<'_>) -> Resolution {
    type_receiver(ctx, ty).map_or(Resolution::Foreign, Resolution::Receiver)
}

/// Classifies an expression whose type TypeScript infers but which the rule cannot resolve to a
/// class syntactically. Literals, functions and operators over them can never be an instance of
/// the class owning the accessed member; anything else (calls, member accesses, `await`, ...) may
/// be, so the access is conservatively treated as a use.
fn inferred_resolution(expr: &Expression<'_>) -> Resolution {
    if matches!(
        expr,
        Expression::ArrayExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::BigIntLiteral(_)
            | Expression::BinaryExpression(_)
            | Expression::BooleanLiteral(_)
            | Expression::ClassExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ImportExpression(_)
            | Expression::ImportMeta(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::ObjectExpression(_)
            | Expression::PrivateInExpression(_)
            | Expression::RegExpLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::Super(_)
            | Expression::TemplateLiteral(_)
            | Expression::UnaryExpression(_)
            | Expression::UpdateExpression(_)
    ) {
        Resolution::Foreign
    } else {
        Resolution::Inferred
    }
}

/// Resolves `new C(...)` to `C`'s class symbol.
fn new_class_symbol(ctx: &LintContext<'_>, new_expr: &NewExpression<'_>) -> Option<SymbolId> {
    let Expression::Identifier(id) = new_expr.callee.get_inner_expression() else { return None };
    let symbol_id = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    ctx.scoping().symbol_flags(symbol_id).is_class().then_some(symbol_id)
}

/// Resolves `Foo` (instance), `typeof Foo` (static), or a union/intersection of those to a class
/// symbol receiver.
fn type_receiver(ctx: &LintContext<'_>, ty: &TSType<'_>) -> Option<Receiver> {
    let (id, is_static) = match ty {
        TSType::TSTypeReference(r) => match &r.type_name {
            TSTypeName::IdentifierReference(id) => (id, false),
            _ => return None,
        },
        TSType::TSTypeQuery(q) => match &q.expr_name {
            TSTypeQueryExprName::IdentifierReference(id) => (id, true),
            _ => return None,
        },
        TSType::TSParenthesizedType(p) => return type_receiver(ctx, &p.type_annotation),
        TSType::TSUnionType(u) => return consistent_receiver(ctx, &u.types),
        TSType::TSIntersectionType(i) => return consistent_receiver(ctx, &i.types),
        _ => return None,
    };
    let symbol_id = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    ctx.scoping()
        .symbol_flags(symbol_id)
        .is_class()
        .then_some(Receiver::ClassSymbol { symbol_id, is_static })
}

/// Resolves a union or intersection type to a receiver when all of its class-referencing
/// constituents resolve to the same class; non-class constituents (`undefined`, arrays, ...)
/// are ignored.
fn consistent_receiver(ctx: &LintContext<'_>, types: &[TSType<'_>]) -> Option<Receiver> {
    let mut receiver: Option<Receiver> = None;
    for ty in types {
        let Some(resolved) = type_receiver(ctx, ty) else { continue };
        match receiver {
            None => receiver = Some(resolved),
            Some(prev) if prev == resolved => {}
            // `Foo | Bar` is ambiguous: the access could belong to either class.
            Some(_) => return None,
        }
    }
    receiver
}

fn is_read(member_expr: &AstNode<'_>, semantic: &Semantic<'_>) -> bool {
    if matches!(member_expr.kind(), AstKind::PrivateInExpression(_)) {
        return true;
    }
    if !member_expr.kind().is_member_expression_kind() {
        return false;
    }

    let Some(parent) = semantic.nodes().ancestors(member_expr.id()).find(|node| {
        !matches!(
            node.kind(),
            AstKind::ParenthesizedExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSInstantiationExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSTypeAssertion(_)
        )
    }) else {
        return false;
    };

    if is_value_context(parent, member_expr, semantic) {
        return true;
    }

    let span = member_expr.span();
    match parent.kind() {
        // Accessing a private field checks the receiver's brand even when the value is discarded.
        AstKind::ExpressionStatement(_) => {
            matches!(member_expr.kind(), AstKind::PrivateFieldExpression(_))
        }
        AstKind::AssignmentExpression(assign_expr) => {
            assign_expr.operator != AssignmentOperator::Assign
                && is_value_context(semantic.nodes().parent_node(parent.id()), parent, semantic)
        }
        AstKind::ForInStatement(for_in) => for_in.right.span().contains_inclusive(span),
        AstKind::ForOfStatement(for_of) => for_of.right.span().contains_inclusive(span),
        AstKind::AssignmentTargetPropertyProperty(prop) => {
            prop.name.is_computed() && prop.name.span().contains_inclusive(span)
        }
        AstKind::ConditionalExpression(conditional_expr) => {
            conditional_expr.test.span().contains_inclusive(span)
        }
        AstKind::LogicalExpression(logical_expr) => {
            // Reading the left side of a logical expression can affect control flow
            // (e.g. `this.#flag && sideEffect()`), even when used as a statement.
            logical_expr.left.span().contains_inclusive(span)
        }
        _ => false,
    }
}

/// Check if the given AST kind represents a context where a value is being read/used
/// `parent` is the parent node, `child` is the child node we're checking
fn is_value_context(parent: &AstNode, child: &AstNode, semantic: &Semantic<'_>) -> bool {
    match parent.kind() {
        AstKind::ReturnStatement(_)
        | AstKind::CallExpression(_)
        | AstKind::NewExpression(_)
        | AstKind::BinaryExpression(_)
        | AstKind::VariableDeclarator(_)
        | AstKind::PropertyDefinition(_)
        | AstKind::ArrayExpression(_)
        | AstKind::ObjectProperty(_)
        | AstKind::ObjectMethodProperty(_)
        | AstKind::JSXExpressionContainer(_)
        | AstKind::ChainExpression(_)
        | AstKind::StaticMemberExpression(_)
        | AstKind::ComputedMemberExpression(_)
        | AstKind::TemplateLiteral(_)
        | AstKind::UnaryExpression(_)
        | AstKind::IfStatement(_)
        | AstKind::SpreadElement(_)
        | AstKind::AssignmentPattern(_)
        | AstKind::SwitchCase(_)
        | AstKind::SwitchStatement(_)
        | AstKind::ThrowStatement(_)
        | AstKind::WhileStatement(_)
        | AstKind::DoWhileStatement(_)
        | AstKind::AwaitExpression(_)
        | AstKind::YieldExpression(_)
        | AstKind::TaggedTemplateExpression(_)
        | AstKind::SequenceExpression(_) => true,
        AstKind::ForStatement(stmt) => {
            stmt.test.as_ref().is_some_and(|test| test.span().contains_inclusive(child.span()))
        }
        AstKind::FormalParameter(p) => {
            p.initializer.as_ref().is_some_and(|init| init.span().contains_inclusive(child.span()))
        }
        AstKind::AssignmentExpression(assign_expr) => {
            // The right-hand side of an assignment is always in a value context (being read for assignment)
            assign_expr.right.span().contains_inclusive(child.span())
        }
        AstKind::ArrowFunctionExpression(arrow) => arrow.is_expression(),
        AstKind::ParenthesizedExpression(_)
        | AstKind::TSAsExpression(_)
        | AstKind::TSSatisfiesExpression(_)
        | AstKind::TSInstantiationExpression(_)
        | AstKind::TSNonNullExpression(_)
        | AstKind::TSTypeAssertion(_)
        | AstKind::UpdateExpression(_)
        | AstKind::ConditionalExpression(_)
        | AstKind::LogicalExpression(_) => {
            let grandparent = semantic.nodes().parent_node(parent.id());
            is_value_context(grandparent, parent, semantic)
        }

        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let mut pass = vec![
        r"
            class Foo { #privateMember = {}; a() { return { ...this.#privateMember }; } }
        ",
        r"
            class Test {
                #prop = undefined

                getProp() {
                    return this.#prop ??= 0
                }
            }
        ",
        r"
            class Test {
                #prop = undefined

                getProp() {
                    return this.#prop ||= 0
                }
            }
        ",
        r"
            class Test {
                #prop = undefined

                getProp() {
                    return this.#prop += 0
                }
            }
        ",
        r"class Foo {}",
        r"class Foo {
                publicMember = 42;
            }",
        r"class Foo {
                #usedMember = 42;
                method() {
                    return this.#usedMember;
                }
            }",
        r"class Foo {
                #usedMember = 42;
                anotherMember = this.#usedMember;
            }",
        r"class Foo {
                #usedMember = 42;
                foo() {
                    anotherMember = this.#usedMember;
                }
            }",
        r"class C {
                #usedMember;

                foo() {
                    bar(this.#usedMember += 1);
                }
            }",
        r"class Foo {
                #usedMember = 42;
                method() {
                    return someGlobalMethod(this.#usedMember);
                }
            }",
        r"class C {
                #usedInOuterClass;

                foo() {
                    return class {};
                }

                bar() {
                    return this.#usedInOuterClass;
                }
            }",
        r"class Foo {
                #usedInForInLoop;
                method() {
                    for (const bar in this.#usedInForInLoop) {

                    }
                }
            }",
        r"class Foo {
                #usedInForOfLoop;
                method() {
                    for (const bar of this.#usedInForOfLoop) {

                    }
                }
            }",
        r"class Foo {
                #usedInAssignmentPattern;
                method() {
                    [bar = 1] = this.#usedInAssignmentPattern;
                }
            }",
        r"class Foo {
                #usedInArrayPattern;
                method() {
                    [bar] = this.#usedInArrayPattern;
                }
            }",
        r"class Foo {
                #usedInAssignmentPattern;
                method() {
                    [bar] = this.#usedInAssignmentPattern;
                }
            }",
        r"class C {
                #usedInObjectAssignment;

                method() {
                    ({ [this.#usedInObjectAssignment]: a } = foo);
                }
            }",
        r"class C {
            set #accessorWithSetterFirst(value) {
                doSomething(value);
            }
            get #accessorWithSetterFirst() {
                return something();
            }
            method() {
                this.#accessorWithSetterFirst += 1;
            }
        }",
        r"class Foo {
            set #accessorUsedInMemberAccess(value) {}

            method(a) {
                [this.#accessorUsedInMemberAccess] = a;
            }
        }",
        r"class C {
            get #accessorWithGetterFirst() {
                return something();
            }
            set #accessorWithGetterFirst(value) {
                doSomething(value);
            }
            method() {
                this.#accessorWithGetterFirst += 1;
            }
        }",
        r"class C {
            #usedInInnerClass;

            method(a) {
                return class {
                    foo = a.#usedInInnerClass;
                }
            }
        }",
        r"class Foo {
                #usedMethod() {
                    return 42;
                }
                anotherMethod() {
                    return this.#usedMethod();
                }
            }",
        r"class C {
            set #x(value) {
                doSomething(value);
            }

            foo() {
                this.#x = 1;
            }
        }",
        r"type Callback<T> = () => Promise<T> | T;

         export class Issue_11039<T> {
            load: () => Promise<T>;

            constructor(callback: Callback<T>) {
                this.load = () => this.#load(callback);
            }

            async #load(callback: Callback<T>) {
                callback;
            }
         }",
        r"class ChildProcess extends EventEmitter { #stdioObject; #createStdioObject() {} get stdio() { return (this.#stdioObject ??= this.#createStdioObject()); } }",
        "export class Foo { readonly #select = 123; override render() { return html`foo=${this.#select}`; } }",
        "export class Foo { #listened = false; bar() { if (!this.#listened) return; this.#listened = false; } } ",
        "export class RichText { #verticalScrollContainer; init() { const verticalScrollContainer = this.#verticalScrollContainer || (this.#verticalScrollContainer = this.verticalScrollContainerGetter?.() || null); } }",
        "class Foo { #a = false; on(data) { return this.#a ? [data] : data; } set setA(value) { this.#a = value; } }",
        "class Foo { #a = false; on(data) { return this.#a ? [data] : data; } }",
        "class WeakReference { #i = 0; inc() { return ++this.#i; }; dec() { return --this.#i; } }",
        "class Foo { #d; constructor(d) { this.#d = d || kDefaultD; } get getD(): string { return this.#d!; } }",
        "class F { #o; initialize(output) { this.#o = output; } text(e) { return this.#o!.text(e); } }",
        "class Foo { #a; constructor(a) { this.#a = a; }; b(b?: string): this { this.#a!.setB(b); return this; } resetA() { this.#a = undefined; } }",
        // Test for static block - issue #13179
        r"let getPrivate; class C { #private; constructor(v) { this.#private = v; } static { getPrivate = klass => klass.#private; } }",
        r"let getPrivate; class C { #private; constructor(v) { this.#private = v; } static { getPrivate = klass => { return klass.#private; } } }",
        r"class C { #field = 1; static { const obj = new C(); console.log(obj.#field); } }",
        r"class C { #method() { return 42; } static { const obj = new C(); obj.#method(); } }",
        r"class C { #field = 1; static { const getField = obj => { return obj.#field; }; } }",
        r"export class Database<const S extends idb.DBSchema> { readonly #db: Promise<idb.IDBPDatabase<S>>; constructor(name: string, version: number, hooks: idb.OpenDBCallbacks<S>) { this.#db = idb.openDB<S>(name, version, hooks); }  async read() { let db = await this.#db; } }",
        r"export class A { #x; constructor(x: number) { this.#x = x; } get(y = this.#x) { return y; } }",
        r"class B { #value = 42; method(param = this.#value) { return param * 2; } }",
        r"class C { #arr = [1, 2, 3]; process(items = this.#arr) { return items.map(x => x * 2); } }",
        r"export class BugClass { readonly #BUG: readonly [] = []; method() { return Math.random() > 0.5 ? this.#BUG : []; } }",
        r"class Foo { #x; #y; method(a, b, c) { return a ? (b ? this.#x : c) : this.#y; } }",
        r"class Foo { #x; method() { return () => a ? this.#x : b; } }",
        r"class Foo { #x; method() { return a && (b ? this.#x : c); } }",
        r"class Foo { #x; method() { fn(a ? this.#x : b); } }",
        r"class Foo { #x; method() { return `${a ? this.#x : b}`; } }",
        r"class Foo { #x; method() { return [a ? this.#x : b]; } }",
        r"class Foo { #x; method() { return { key: a ? this.#x : b }; } }",
        r"class Foo { #x; method(val) { switch(val) { case (a ? this.#x : b): break; } } }",
        r"class Foo { #x; method() { throw a ? this.#x : new Error(); } }",
        r"class Foo { #x; method() { while (a ? this.#x : b) {} } }",
        r"class Bug { #flag = false; foo() { this.#flag && console.log('spam'); } }",
        r"class Foo { #a; #b; #c; method() { return this.#a ? this.#b : this.#c; } }",
        // Issue #15548: Private member used in logical expression on RHS of assignment
        r"class ExampleFoo { #foo = 0; foo(foo) { foo = foo ?? this.#foo; return foo; } }",
        // Issue #15548: Private member used in update expression on RHS of assignment
        r"class ExampleBar { #bar = 0; bar(bar) { bar = ++this.#bar; return bar; } }",
        r"class Foo { #awaitedMember; async method() { await this.#awaitedMember; } }",
        r"class Test { #url: string; constructor(url: string) { this.#url = url; } open() { return new WebSocket(this.#url); } }",
        r"export class Foo { #fetch: typeof fetch; constructor() { this.#fetch = fetch; } async bar() { return (0, this.#fetch)('https://example.com'); } }",
        r"export class StateMachine { #state = 'idle'; step() { switch (this.#state) { case 'idle': { this.#state = 'running'; break; } case 'running': { this.#state = 'done'; break; } } } }",
        r"class Stopper { #promise; async stop() { this.#promise ??= this.makePromise(); await this.#promise; } makePromise() { return Promise.resolve(); } }",
        "class C {
            #usedInInnerClass;

            method(a) {
                return class {
                    foo = a.#usedInInnerClass;
                }
            }
        }",
        "class C { #x; m() { return class { #y; n(o) { return o.#x + this.#y; } }; } }",
        "class C { #m() {} run(o) { return class { go() { o.#m(); } }; } }",
        "class Token { #brand; static isToken(value) { return #brand in value; } }",
        "class Token { #brand; static assert(value) { value.#brand; } }",
        "class Stream { #items; *values() { yield* this.#items; } }",
        "class Query { #sql; run() { this.#sql`select 1`; } }",
        "class Worker { #running; run() { for (; this.#running;) tick(); } }",
    ];

    let mut fail = vec![
        r"class Foo {
                #unusedMember = 5;
            }",
        r"class First {}
            class Second {
                #unusedMemberInSecondClass = 5;
            }",
        r"class First {
                #unusedMemberInFirstClass = 5;
            }
            class Second {}",
        r"class First {
                #firstUnusedMemberInSameClass = 5;
                #secondUnusedMemberInSameClass = 5;
            }",
        r"class Foo {
                #usedOnlyInWrite = 5;
                method() {
                    this.#usedOnlyInWrite = 42;
                }
            }",
        r"class Foo {
                #usedOnlyInWriteStatement = 5;
                method() {
                    this.#usedOnlyInWriteStatement += 42;
                }
            }",
        r"class C {
                #usedOnlyInIncrement;

                foo() {
                    this.#usedOnlyInIncrement++;
                }
            }",
        r"class C {
                #unusedInOuterClass;

                foo() {
                    return class {
                        #unusedInOuterClass;

                        bar() {
                            return this.#unusedInOuterClass;
                        }
                    };
                }
            }",
        r"class C {
                #unusedOnlyInSecondNestedClass;

                foo() {
                    return class {
                        #unusedOnlyInSecondNestedClass;

                        bar() {
                            return this.#unusedOnlyInSecondNestedClass;
                        }
                    };
                }

                baz() {
                    return this.#unusedOnlyInSecondNestedClass;
                }

                bar() {
                    return class {
                        #unusedOnlyInSecondNestedClass;
                    }
                }
            }",
        r"class Foo {
                #unusedMethod() {}
            }",
        r"class Foo {
                #unusedMethod() {}
                #usedMethod() {
                    return 42;
                }
                publicMethod() {
                    return this.#usedMethod();
                }
            }",
        r"class Foo {
                set #unusedSetter(value) {}
            }",
        r"class Foo {
                #unusedForInLoop;
                method() {
                    for (this.#unusedForInLoop in bar) {

                    }
                }
            }",
        r"class Foo {
                #unusedForOfLoop;
                method() {
                    for (this.#unusedForOfLoop of bar) {

                    }
                }
            }",
        r"class Foo {
                #unusedInDestructuring;
                method() {
                    ({ x: this.#unusedInDestructuring } = bar);
                }
            }",
        r"class Foo {
                #unusedInRestPattern;
                method() {
                    [...this.#unusedInRestPattern] = bar;
                }
            }",
        r"class Foo {
                #unusedInAssignmentPattern;
                method() {
                    [this.#unusedInAssignmentPattern = 1] = bar;
                }
            }",
        r"class Foo {
                #unusedInAssignmentPattern;
                method() {
                    [this.#unusedInAssignmentPattern] = bar;
                }
            }",
        r"class C {
                #usedOnlyInTheSecondInnerClass;

                method(a) {
                    return class {
                        #usedOnlyInTheSecondInnerClass;

                        method2(b) {
                            foo = b.#usedOnlyInTheSecondInnerClass;
                        }

                        method3(b) {
                            foo = b.#usedOnlyInTheSecondInnerClass;
                        }
                    }
                }
            }",
        r"class StatementLogicalAssignment { #prop; method() { this.#prop ??= 1; } }",
        r"class Foo { #unused; method() { Math.random() > 0.5 ? this.#unused : []; } }",
        r"class Foo { #x; #y; method(a, b, c) { a ? (b ? this.#x : c) : this.#y; } }",
        r"class Foo { #x; method() { a && (b ? this.#x : c); } }",
        r"class Foo { #a; #b; #c; method() { this.#a ? this.#b : this.#c; } }",
        "class C { #x; m() { return class { #x; n(o) { return o.#x; } }; } }",
    ];

    let pass_typescript = vec![
        "
            class C {
              private value = 1;
              read() {
                const other = new C();
                return other.value;
              }
            }
                ",
        "
            class C {
              private value = 1;
              read() {
                return new C().value;
              }
            }
                ",
        "
            class Outer {
              private value = 1;
              make(other: Outer) {
                return class Inner {
                  private value = 2;
                  read() { return other.value + this.value; }
                };
              }
            }
                ",
        "
            class Foo {
              private value = 1;
              method() {
                const self = this;
                return () => this.value + self.value;
              }
            }
                ",
        "class Foo {}",
        "
            class Foo {
              publicMember = 42;
            }
                ",
        "
            class Foo {
              public publicMember = 42;
            }
                ",
        "
            class Foo {
              protected publicMember = 42;
            }
                ",
        "
            class C {
              #usedInInnerClass;

              method(a) {
                return class {
                  foo = a.#usedInInnerClass;
                };
              }
            }
                ",
        "
            class C {
              private accessor accessorMember = 42;

              method() {
                return this.accessorMember;
              }
            }
                  ",
        "
            class C {
              private static staticMember = 42;

              static method() {
                return this.staticMember;
              }
            }
                ",
        "
            class C {
              private static staticMember = 42;

              method() {
                return C.staticMember;
              }
            }
                  ",
        "
            class Test1 {
              constructor(private parameterProperty: number) {}
              method() {
                return this.parameterProperty;
              }
            }
                ",
        "
            class Test1 {
              constructor(private readonly parameterProperty: number) {}
              method() {
                return this.parameterProperty;
              }
            }
                ",
        "
            class Test1 {
              constructor(private readonly parameterProperty: number = 1) {}
              method() {
                return this.parameterProperty;
              }
            }
                ",
        "
            class Foo {
              private prop: number;

              method(thing: Foo) {
                return thing.prop;
              }
            }
                ",
        "
            class Foo {
              private static staticProp: number;

              method(thing: typeof Foo) {
                return thing.staticProp;
              }
            }
                ",
        "
            class Foo {
              private prop: number;

              method() {
                const self = this;
                return self.prop;
              }
            }
                ",
        "
            class Foo {
              #privateMember = 42;
              method() {
                return this.#privateMember;
              }
            }
                ",
        "
            class Foo {
              private privateMember = 42;
              method() {
                return this.privateMember;
              }
            }
                ",
        "
            class Foo {
              #privateMember = 42;
              anotherMember = this.#privateMember;
            }
                ",
        "
            class Foo {
              private privateMember = 42;
              anotherMember = this.privateMember;
            }
                ",
        "
            class Foo {
              #privateMember = 42;
              foo() {
                anotherMember = this.#privateMember;
              }
            }
                ",
        "
            class Foo {
              private privateMember = 42;
              foo() {
                anotherMember = this.privateMember;
              }
            }
                ",
        "
            class C {
              #privateMember;

              foo() {
                bar((this.#privateMember += 1));
              }
            }
                ",
        "
            class C {
              private privateMember;

              foo() {
                bar((this.privateMember += 1));
              }
            }
                ",
        "
            class Foo {
              #privateMember = 42;
              method() {
                return someGlobalMethod(this.#privateMember);
              }
            }
                ",
        "
            class Foo {
              private privateMember = 42;
              method() {
                return someGlobalMethod(this.privateMember);
              }
            }
                ",
        "
            class C {
              #privateMember;

              foo() {
                return class {};
              }

              bar() {
                return this.#privateMember;
              }
            }
                ",
        "
            class C {
              private privateMember;

              foo() {
                return class {};
              }

              bar() {
                return this.privateMember;
              }
            }
                ",
        "
            class Foo {
              #privateMember;
              method() {
                for (const bar in this.#privateMember) {
                }
              }
            }
                ",
        "
            class Foo {
              private privateMember;
              method() {
                for (const bar in this.privateMember) {
                }
              }
            }
                ",
        "
            class Foo {
              #privateMember;
              method() {
                for (const bar of this.#privateMember) {
                }
              }
            }
                ",
        "
            class Foo {
              private privateMember;
              method() {
                for (const bar of this.privateMember) {
                }
              }
            }
                ",
        "
            class Foo {
              #privateMember;
              method() {
                [bar = 1] = this.#privateMember;
              }
            }
                ",
        "
            class Foo {
              private privateMember;
              method() {
                [bar = 1] = this.privateMember;
              }
            }
                ",
        "
            class Foo {
              #privateMember;
              method() {
                [bar] = this.#privateMember;
              }
            }
                ",
        "
            class Foo {
              private privateMember;
              method() {
                [bar] = this.privateMember;
              }
            }
                ",
        "
            class C {
              #privateMember;

              method() {
                ({ [this.#privateMember]: a } = foo);
              }
            }
                ",
        "
            class C {
              private privateMember;

              method() {
                ({ [this.privateMember]: a } = foo);
              }
            }
                ",
        "
            class C {
              set #privateMember(value) {
                doSomething(value);
              }
              get #privateMember() {
                return something();
              }
              method() {
                this.#privateMember += 1;
              }
            }
                ",
        "
            class C {
              private set privateMember(value) {
                doSomething(value);
              }
              private get privateMember() {
                return something();
              }
              method() {
                this.privateMember += 1;
              }
            }
                ",
        "
            class Foo {
              set #privateMember(value) {}

              method(a) {
                [this.#privateMember] = a;
              }
            }
                ",
        "
            class Foo {
              private set privateMember(value) {}

              method(a) {
                [this.privateMember] = a;
              }
            }
                ",
        "
            class C {
              get #privateMember() {
                return something();
              }
              set #privateMember(value) {
                doSomething(value);
              }
              method() {
                this.#privateMember += 1;
              }
            }
                ",
        "
            class C {
              private get privateMember() {
                return something();
              }
              private set privateMember(value) {
                doSomething(value);
              }
              method() {
                this.privateMember += 1;
              }
            }
                ",
        "
            class Foo {
              private privateMember;
              private privateMember2;

              method() {
                const { privateMember, privateMember2 } = this;
                console.log(privateMember, privateMember2);
              }
            }
                ",
        "
            class Foo {
              private static staticMember = 1;
              static method() {
                const { staticMember } = this;
                console.log(staticMember);
              }
            }
                ",
        "
            class Foo {
              private privateMember = 1;
              method() {
                const { privateMember } = this;
              }
            }
                ",
        "
            class Foo {
              private privateMember = 1;
              method() {
                const { privateMember: privateMember2 } = this;
              }
            }
                ",
        "
            class Foo {
              private privateMember = 1;

              method() {
                let privateMember;
                ({ privateMember } = this);
              }
            }
                ",
        "
            class Foo {
              private privateMember = 1;

              method() {
                const foo = ({ privateMember } = this) => {};
              }
            }
                ",
        "
            class Foo {
              private privateMember;

              method() {
                const { privateMember: used } = this;
              }
            }
                ",
        "
            class Foo {
              #privateMember() {
                return 42;
              }
              anotherMethod() {
                return this.#privateMember();
              }
            }
                ",
        "
            class Foo {
              private privateMember() {
                return 42;
              }
              anotherMethod() {
                return this.privateMember();
              }
            }
                ",
        "
            class C {
              set #privateMember(value) {
                doSomething(value);
              }

              foo() {
                this.#privateMember = 1;
              }
            }
                ",
        "
            class C {
              private set privateMember(value) {
                doSomething(value);
              }

              foo() {
                this.privateMember = 1;
              }
            }
                ",
        "
            class C {
              private obj?: Record<string, number>;
              method() {
                for (const key in this.obj!) {
                  doSomething(key);
                }
              }
            }
                ",
        "
            class C {
              private items?: number[];
              method() {
                for (const item of (this.items as number[])) {
                  doSomething(item);
                }
              }
            }
                ",
        "
            class C {
              private key?: string;
              method(bar: Record<string, number>) {
                let a;
                ({ [this.key!]: a } = bar);
                return a;
              }
            }
                ",
        "
            class C {
              #flag;
              private otherFlag?: boolean;
              method() {
                (this.#flag) ? doA() : doB();
                this.otherFlag! ? doA() : doB();
              }
            }
                ",
        "
            class Outer extends (class Base {
              private x = 1;
              getX() {
                return this.x;
              }
            }) {
              private y = 2;
              getY() {
                return this.y;
              }
            }
                ",
        "
            namespace Foo {
              export const y = 1;
            }
            class Foo {
              private static x = 1;
              method() {
                return Foo.x + Foo.y;
              }
            }
                ",
        // Aliased and union-typed receivers (#32721)
        "
            class Foo {
              private prop: number;

              method() {
                const self1 = this;
                const self2 = self1;
                return self2.prop;
              }
            }
                ",
        "
            class Foo {
              private reveal() {}

              static revealFrom(xs: Map<string, Foo>, key: string): void {
                const view = xs.get(key);
                if (view) {
                  view.reveal();
                }
              }
            }
                ",
        "class Foo { private reveal() {} m(getFoo: () => Foo | undefined) { const f: Foo | undefined = getFoo(); if (f) { f.reveal(); } } }",
        "class Foo { private reveal() {} m(f: Foo | undefined) { if (f) { f.reveal(); } } }",
        "class Foo { private reveal() {} m(f: Foo | Foo[]) { if (!Array.isArray(f)) { f.reveal(); } } }",
        "class Foo { private reveal() {} m(f: Foo) { const g = f; g.reveal(); } }",
        "class Foo { private reveal() {} m(getFoo: () => Foo | undefined) { const a = getFoo(); const b = a; if (b) { b.reveal(); } } }",
        "class Foo { private static sm = 1; m() { const Alias = Foo; return Alias.sm; } }",
        "class Foo { private reveal() {} m(getFoo: () => Foo) { getFoo().reveal(); } }",
        "class Foo { private reveal() {} m(f = new Foo()) { f.reveal(); } }",
        "class Foo { private reveal() {} m(x: unknown) { const f = x as Foo; f.reveal(); } }",
        "class Foo { private reveal() {} private current?: Foo; m() { this.current?.reveal(); } }",
        "class Foo { private reveal() {} m(xs: Map<string, Foo>) { for (const f of xs.values()) { f.reveal(); } } }",
    ];

    let fail_typescript = vec![
        "
            class C {
              #unusedInOuterClass;

              foo() {
                return class D {
                  #unusedInOuterClass;

                  bar() {
                    return this.#unusedInOuterClass;
                  }
                };
              }
            }
                  ",
        "
            class C {
              #unusedOnlyInSecondNestedClass;

              foo() {
                return class {
                  #unusedOnlyInSecondNestedClass;

                  bar() {
                    return this.#unusedOnlyInSecondNestedClass;
                  }
                };
              }

              baz() {
                return this.#unusedOnlyInSecondNestedClass;
              }

              bar() {
                return class {
                  #unusedOnlyInSecondNestedClass;
                };
              }
            }
                  ",
        "
            class C {
              #usedOnlyInTheSecondInnerClass;

              method(a) {
                return class {
                  #usedOnlyInTheSecondInnerClass;

                  method2(b) {
                    foo = b.#usedOnlyInTheSecondInnerClass;
                  }

                  method3(b) {
                    foo = b.#usedOnlyInTheSecondInnerClass;
                  }
                };
              }
            }
                  ",
        "
            class C {
              private static value = 1;
              private value = 2;
              read() { return this.value; }
            }
                  ",
        "
            class Outer {
              private value = 1;
              make() {
                return class {
                  value = 2;
                  read() { return this.value; }
                };
              }
            }
                  ",
        "
            class Foo {
              private static value = 1;
              method(Other) {
                const Foo = Other;
                return Foo.value;
              }
            }
                  ",
        "
            class C {
              private accessor accessorMember = 42;
            }
                  ",
        "
            class C {
              private static staticMember = 42;
            }
                  ",
        "
            class Test1 {
              constructor(private parameterProperty: number) {}
            }
                  ",
        "
            class Test1 {
              constructor(private readonly parameterProperty: number) {}
            }
                  ",
        "
            class Test1 {
              constructor(private readonly parameterProperty: number = 1) {}
            }
                  ",
        "
            class C {
              private usedOutsideClass;
            }

            const instance = new C();
            console.log(instance.usedOutsideClass);
                  ",
        "
            class C {
              private usedOutsideClass;
            }

            const instance = new C();
            console.log(instance['usedOutsideClass']);
                  ",
        "
            class Foo {
              #privateMember = 5;
            }
                  ",
        "
            class Foo {
              private privateMember = 5;
            }
                  ",
        "
            class First {}
            class Second {
              #privateMember = 5;
            }
                  ",
        "
            class First {}
            class Second {
              private privateMember = 5;
            }
                  ",
        "
            class First {
              #privateMember = 5;
            }
            class Second {}
                  ",
        "
            class First {
              private privateMember = 5;
            }
            class Second {}
                  ",
        "
            class First {
              #privateMember = 5;
              #privateMember2 = 5;
            }
                  ",
        "
            class First {
              private privateMember = 5;
              private privateMember2 = 5;
            }
                  ",
        "
            class Foo {
              #privateMember = 5;
              method() {
                this.#privateMember = 42;
              }
            }
                  ",
        "
            class Foo {
              private privateMember = 5;
              method() {
                this.privateMember = 42;
              }
            }
                  ",
        "
            class Foo {
              #privateMember = 5;
              method() {
                this.#privateMember += 42;
              }
            }
                  ",
        "
            class Foo {
              private privateMember = 5;
              method() {
                this.privateMember += 42;
              }
            }
                  ",
        "
            class C {
              #privateMember;

              foo() {
                this.#privateMember++;
              }
            }
                  ",
        "
            class C {
              private privateMember;

              foo() {
                this.privateMember++;
              }
            }
                  ",
        "
            class Foo {
              #privateMember() {}
            }
                  ",
        "
            class Foo {
              private privateMember() {}
            }
                  ",
        "
            class Foo {
              #privateMember() {}
              #privateMemberUsed() {
                return 42;
              }
              publicMethod() {
                return this.#privateMemberUsed();
              }
            }
                  ",
        "
            class Foo {
              private privateMember() {}
              private privateMemberUsed() {
                return 42;
              }
              publicMethod() {
                return this.privateMemberUsed();
              }
            }
                  ",
        "
            class Foo {
              set #privateMember(value) {}
            }
                  ",
        "
            class Foo {
              private set privateMember(value) {}
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                for (this.#privateMember in bar) {
                }
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                for (this.privateMember in bar) {
                }
              }
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                for (this.#privateMember of bar) {
                }
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                for (this.privateMember of bar) {
                }
              }
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                ({ x: this.#privateMember } = bar);
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                ({ x: this.privateMember } = bar);
              }
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                [...this.#privateMember] = bar;
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                [...this.privateMember] = bar;
              }
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                [this.#privateMember = 1] = bar;
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                [this.privateMember = 1] = bar;
              }
            }
                  ",
        "
            class Foo {
              #privateMember;
              method() {
                [this.#privateMember] = bar;
              }
            }
                  ",
        "
            class Foo {
              private privateMember;
              method() {
                [this.privateMember] = bar;
              }
            }
                  ",
        "
            class Foo {
              private privateMember;

              method() {
                const { unused: privateMember } = this;
              }
            }
                  ",
        "
            const foo = 'bar';
            class Foo {
              private foo = 1;

              method() {
                const { [foo]: test } = this;
              }
            }
                  ",
        "
            const foo = 'bar';
            class Foo {
              private foo = 1;
              private bar = 2;

              method() {
                const { [foo]: test } = this;
              }
            }
                  ",
        // Receivers that provably are not the owning class, unlike #32721's inferred ones
        "class Foo { private reveal() {} m(s: string) { s.reveal; } }",
        "class Foo { private reveal() {} m() { const n = 42; n.reveal; } }",
        "class Foo { private reveal() {} m(x: unknown) { const f = x as Bar; f.reveal; } } class Bar { reveal() {} }",
    ];

    pass.extend(pass_typescript);
    fail.extend(fail_typescript);

    Tester::new(NoUnusedPrivateClassMembers::NAME, NoUnusedPrivateClassMembers::PLUGIN, pass, fail)
        .test_and_snapshot();
}
