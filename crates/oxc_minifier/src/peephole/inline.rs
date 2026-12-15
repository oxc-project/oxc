use crate::generated::ancestor::Ancestor;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue},
    side_effects::MayHaveSideEffects,
};
use oxc_span::GetSpan;
use oxc_syntax::symbol::{SymbolFlags, SymbolId};

use crate::TraverseCtx;
use crate::symbol_value::{FreshValueKind, InitializedValue, SymbolValue, ValueOrigin};

use super::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    pub fn init_symbol_value(decl: &VariableDeclarator<'a>, ctx: &mut TraverseCtx<'a>) {
        let Ancestor::VariableDeclarationDeclarations(declaration) = ctx.parent() else {
            unreachable!();
        };
        let declaration_kind = *declaration.kind();
        let BindingPattern::BindingIdentifier(ident) = &decl.id else { return };
        let symbol_id = ident.symbol_id();
        // Evaluate the initializer's constant once; reuse it for the value-context
        // constant and the boolean-falsy fact below. `None` for a non-constant or
        // absent initializer.
        let init_constant = decl.init.as_ref().and_then(|e| e.evaluate_value(ctx));
        // Whether the initializer is an explicit falsy constant (not the implicit
        // `undefined` of `var x;`, which `init_constant` leaves `None`). Fed to
        // `init_value`, which turns it into the `boolean_falsy` fact (see
        // `SymbolValue::boolean_falsy`).
        let falsy_init = init_constant.as_ref().is_some_and(Self::is_falsy_constant);
        let is_body_statement = Self::is_declaration_in_body_statement_list(ctx);
        let declaration_in_body_statement_list = !declaration_kind.is_var() || is_body_statement;
        let is_straight_line = !declaration_kind.is_using()
            && declaration_in_body_statement_list
            && (is_body_statement || matches!(ctx.ancestor(1), Ancestor::BlockStatementBody(_)));
        let value = if Self::is_for_statement_init(ctx) {
            // for-statement initializers have their value set by the for statement itself.
            None
        } else if let Some(Expression::Identifier(ident)) = &decl.init
            && init_constant.is_none()
            && is_straight_line
        {
            Self::local_alias(ident, symbol_id, ctx)
        } else if declaration_kind.is_var()
            && let Some(constant) = &init_constant
            && let Some(init) = &decl.init
            && (!is_body_statement
                || !Self::is_hoisted_var_inlineable(symbol_id, ident.name, init, constant, ctx))
        {
            // `var` is hoisted: reads before the initializer line see `undefined`.
            // Skip unless the safety predicate proves no such read exists.
            None
        } else if declaration_kind.is_var()
            && decl.init.is_none()
            && !Self::is_module_scope_symbol(symbol_id, ctx)
        {
            // Keep the new fact module-scoped. Script globals alias the global
            // object, and function-scoped vars have additional runtime cases.
            None
        } else {
            // No initializer hoists to `undefined`; otherwise reuse the constant.
            decl.init
                .as_ref()
                .map_or(Some(ConstantValue::Undefined), |_| init_constant)
                .map(InitializedValue::Constant)
        };
        // A conditional `var` may still hold its previous value or hoisted
        // `undefined`, so its initializer alone cannot prove the binding fresh.
        let kind = if declaration_in_body_statement_list {
            decl.init.as_ref().map_or(FreshValueKind::None, Self::fresh_value_kind)
        } else {
            FreshValueKind::None
        };
        let implicit_undefined = decl
            .init
            .as_ref()
            .is_none_or(|init| Self::is_direct_implicit_undefined_alias(init, ctx));
        let origin =
            Self::declarator_origin(decl, declaration_kind, is_straight_line, symbol_id, ctx);
        ctx.init_value(symbol_id, value, kind, falsy_init, implicit_undefined, origin);
    }

    fn declarator_origin(
        decl: &VariableDeclarator<'a>,
        declaration_kind: VariableDeclarationKind,
        is_straight_line: bool,
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> ValueOrigin {
        // Save this before later references are visited. By the time we join
        // declarations the whole statement list has already been traversed.
        if declaration_kind == VariableDeclarationKind::Let
            && decl.init.as_ref().is_none_or(|init| ctx.is_expression_undefined(init))
            && !ctx.state.symbols.seen_references.has_bit(symbol_id.index())
        {
            return ValueOrigin::BareLet;
        }

        if !is_straight_line || decl.init.is_none() {
            return ValueOrigin::Other;
        }
        let body_scope = ctx.state.body_frames.last().scope_id;
        // Check heritage at the initializer, while only earlier facts are available.
        // This builds the proof one superclass at a time, so a cycle cannot seed a fact.
        if let Some(Expression::ClassExpression(class)) = &decl.init
            && ctx.current_scope_id() == body_scope
            && ctx.scoping().symbol_scope_id(symbol_id) == body_scope
            && !Self::is_script_root_scope(ctx)
            && ctx.scoping().symbol_redeclarations(symbol_id).is_empty()
            && Self::class_construction_is_inert(class, ctx)
        {
            return ValueOrigin::InertClass { derived: class.heritage.is_some() };
        }
        ValueOrigin::InitializedLocal
    }

    fn local_alias(
        ident: &IdentifierReference<'a>,
        alias: SymbolId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<InitializedValue<'a>> {
        let symbols = &ctx.state.symbols;
        let references = symbols.usage(alias);
        if references.has_writes()
            || references.has_only_member_write_target_reads()
            || symbols.seen_references.has_bit(alias.index())
            || symbols.is_implicitly_observable(alias)
            || ctx.is_tree_shake_only()
            || !Self::can_remove_unused_declarators(ctx)
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return None;
        }
        let scoping = ctx.scoping();
        let source = scoping.get_reference(ident.reference_id()).symbol_id()?;
        if !scoping.symbol_redeclarations(alias).is_empty()
            || symbols.references(source).has_writes()
            || !scoping.symbol_redeclarations(source).is_empty()
            || !Self::is_initialized_local(source, ctx)
        {
            return None;
        }
        let alias_scope = ctx.current_scope_id();
        if scoping.get_resolved_references(alias).any(|read| {
            let scope = read.scope_id();
            scope != alias_scope
                && (Self::read_crosses_function_boundary(scope, alias_scope, ctx)
                    || scoping.find_binding(scope, ident.name) != Some(source))
        }) {
            return None;
        }
        let effect = symbols.member_write_effect(alias);
        if effect.is_hazardous() {
            ctx.state.symbols.record_member_write_effect(source, effect);
        }
        Some(InitializedValue::LocalAlias(ident.name, source))
    }

    fn is_initialized_local(source: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let body = ctx.current_hoist_scope_id();
        let flags = scoping.scope_flags(body);
        let scope = scoping.symbol_scope_id(source);
        if !flags.is_strict_mode()
            || !(flags.is_function() || (flags.is_top() && ctx.source_type().is_module()))
            || (scope != body && !scoping.scope_is_descendant_of(scope, body))
        {
            return false;
        }
        let binding = scoping.symbol_flags(source);
        if binding.is_function() {
            return !binding.contains(SymbolFlags::FunctionExpression);
        }
        if matches!(
            ctx.state.symbols.value(source).map(|value| value.origin),
            Some(ValueOrigin::InitializedLocal | ValueOrigin::InertClass { .. })
        ) {
            return true;
        }
        if !binding.is_function_scoped_declaration() || scope != body || !flags.is_function() {
            return false;
        }
        ctx.ancestors()
            .find_map(|ancestor| match ancestor {
                Ancestor::FunctionBody(function) => Some(function.params()),
                Ancestor::ArrowFunctionExpressionBody(arrow) => Some(arrow.params()),
                _ => None,
            })
            .is_some_and(|params| {
                params.iter_bindings().any(|pattern| {
                    pattern.any_binding_identifiers(&mut |id| id.symbol_id() == source)
                })
            })
    }

    /// Preserve the provenance of an implicit `undefined` through direct
    /// aliases. Materializing the value as `void 0` can be larger than keeping
    /// the alias and can preempt statement-level single-use substitution.
    fn is_direct_implicit_undefined_alias(init: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        init.get_identifier_reference()
            .and_then(|ident| ctx.scoping().get_reference(ident.reference_id()).symbol_id())
            .and_then(|symbol_id| ctx.state.symbols.value(symbol_id))
            .is_some_and(|value| value.implicit_undefined)
    }

    /// A `ConstantValue` that coerces to `false` (`false`, `0`/`-0`/`NaN`, `""`,
    /// `null`, `undefined`). BigInt is skipped conservatively.
    fn is_falsy_constant(cv: &ConstantValue<'a>) -> bool {
        match cv {
            ConstantValue::Boolean(b) => !b,
            ConstantValue::Number(n) => n.is_nan() || *n == 0.0,
            ConstantValue::String(s) => s.is_empty(),
            ConstantValue::Null | ConstantValue::Undefined => true,
            ConstantValue::BigInt(_) => false,
        }
    }

    /// Whether a declaration is a direct item in the current body rather than
    /// nested in another statement position. Other positions are rejected
    /// conservatively: in particular, brace-less conditional bodies carry no
    /// scope that could reveal that the initializer is optional (#24531).
    fn is_declaration_in_body_statement_list(ctx: &TraverseCtx<'a>) -> bool {
        for ancestor in ctx.ancestors() {
            match ancestor {
                Ancestor::VariableDeclarationDeclarations(_)
                | Ancestor::ExportDeclarationDeclaration(_) => {}
                Ancestor::ProgramBody(_)
                | Ancestor::FunctionBodyStatements(_)
                | Ancestor::StaticBlockBody(_) => return true,
                _ => return false,
            }
        }
        false
    }

    /// A direct body declaration dominates later reads in the same activation.
    /// Reject earlier references because statement-list rewrites can revisit them.
    /// After a potentially observable statement, nested readers must themselves
    /// be unreachable before assignment, including through other hoisted functions.
    fn is_hoisted_var_inlineable(
        symbol_id: SymbolId,
        name: Ident<'a>,
        init: &Expression<'a>,
        constant: &ConstantValue<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let frame = ctx.state.body_frames.last();
        let references = ctx.state.symbols.usage(symbol_id);
        if Self::is_script_root_scope(ctx)
            || ctx.current_scope_id() != frame.scope_id
            || !references.has_reads()
            || references.has_writes()
        {
            return false;
        }
        if !ctx.current_scope_flags().is_strict_mode() && frame.annex_b_functions.contains(&name) {
            return false;
        }
        let allow_local = !ctx.state.symbols.seen_references.has_bit(symbol_id.index())
            && !ctx.state.symbols.is_implicitly_observable(symbol_id)
            && Self::can_remove_unused_declarators(ctx)
            && SymbolValue::can_inline_constant(constant, references);
        let allow_closure = !frame.hoisted_var_inlining_unsafe && !init.may_have_side_effects(ctx);
        if allow_local {
            return allow_closure || Self::only_reachable_after_init(symbol_id, ctx);
        }
        allow_closure
            && ctx.scoping().get_resolved_references(symbol_id).filter(|read| read.is_read()).all(
                |read| Self::read_crosses_function_boundary(read.scope_id(), frame.scope_id, ctx),
            )
    }

    fn only_reachable_after_init(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        const MAX_SYMBOLS: usize = 32;
        const MAX_CALLER_REFERENCES: usize = 128;

        let scoping = ctx.scoping();
        let body = ctx.current_scope_id();
        let symbols = &ctx.state.symbols;
        let mut pending = [symbol_id; MAX_SYMBOLS];
        let mut caller_references = 0;
        let mut len = 1;
        let mut index = 0;
        while index < len {
            let target = pending[index];
            index += 1;
            for read in scoping.get_resolved_references(target).filter(|read| read.is_read()) {
                let Some(scope) = scoping
                    .scope_ancestors(read.scope_id())
                    .take_while(|&scope| scope != body)
                    .filter(|&scope| scoping.scope_flags(scope).is_function())
                    .last()
                else {
                    continue;
                };
                let Some(owner) =
                    symbols.liveness().and_then(|live| live.function_declaration(scope))
                else {
                    return false;
                };
                if pending[..len].contains(&owner) {
                    continue;
                }
                caller_references += scoping.get_resolved_reference_ids(owner).len();
                if caller_references > MAX_CALLER_REFERENCES
                    || len == pending.len()
                    || symbols.seen_references.has_bit(owner.index())
                    || symbols.is_implicitly_observable(owner)
                    || scoping.symbol_scope_id(owner) != body
                    || !scoping.symbol_redeclarations(owner).is_empty()
                {
                    return false;
                }
                pending[len] = owner;
                len += 1;
            }
        }
        true
    }

    /// Whether a symbol is declared in the root scope of a module.
    fn is_module_scope_symbol(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        ctx.source_type().is_module()
            && ctx.scoping().symbol_scope_id(symbol_id) == ctx.scoping().root_scope_id()
    }

    /// Classify the fresh value an expression creates (a value that cannot alias
    /// another binding and has no setters/getters that could trigger side effects
    /// on property writes), or `FreshValueKind::None` when it is not fresh.
    fn fresh_value_kind(expr: &Expression<'a>) -> FreshValueKind {
        match expr {
            Expression::ArrayExpression(_) => FreshValueKind::Array,
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => {
                FreshValueKind::Function
            }
            Expression::ObjectExpression(obj) => {
                // Object literals with setter/getter properties are not safe to treat as fresh.
                // Setters trigger side effects on property writes.
                // Getter-only properties throw TypeError in strict mode on write.
                // Also check property values for nested setters/getters.
                let has_side_effects = obj.properties.iter().any(|prop| match prop {
                    ObjectPropertyKind::ObjectProperty(p) => {
                        Self::expression_has_setter_or_getter(&p.value)
                            // `{ __proto__: ... }` sets the prototype chain and could
                            // install setters that make property writes side-effectful.
                            || p.key.is_specific_literal_name("__proto__")
                    }
                    ObjectPropertyKind::MethodProperty(p) => p.kind.is_accessor(),
                    ObjectPropertyKind::SpreadProperty(_) => false,
                });
                if has_side_effects { FreshValueKind::None } else { FreshValueKind::Object }
            }
            Expression::ClassExpression(class) => {
                if Self::class_may_have_property_side_effects(class) {
                    FreshValueKind::None
                } else {
                    FreshValueKind::Class
                }
            }
            _ => FreshValueKind::None,
        }
    }

    /// Check if a class may have side effects on property writes.
    /// Returns `true` if the class has static setters, static accessor properties,
    /// static property definitions with values, or an `extends` clause.
    /// Following SWC's approach: any class with static property definitions
    /// is not considered fresh, because the static initializer runs during
    /// class creation and defines the property via `[[DefineOwnProperty]]`.
    fn class_may_have_property_side_effects(class: &Class<'a>) -> bool {
        // Classes with `extends` may inherit static setters from the parent.
        // We can't statically determine the parent's static setters,
        // so conservatively mark as non-fresh.
        if class.heritage.is_some() {
            return true;
        }
        // Class-level decorators run arbitrary code during class creation and can
        // replace the constructor or install setters — never fresh.
        if !class.decorators.is_empty() {
            return true;
        }
        class.body.body.iter().any(|element| match element {
            ClassElement::MethodDefinition(method) => {
                // Any decorator can install a setter or replace the member.
                !method.decorators.is_empty()
                    // A static getter OR setter makes a write to that key throw in
                    // strict mode (a get-only accessor has no [[Set]]; a setter runs
                    // on write), so neither is a droppable fresh-value write.
                    || (method.r#static && method.kind.is_accessor())
            }
            // `static accessor foo` auto-generates a getter+setter pair.
            ClassElement::AccessorProperty(prop) => prop.r#static || !prop.decorators.is_empty(),
            // Any static property definition with a value prevents fresh marking.
            // The value is evaluated during class creation and could interact with
            // property writes in unexpected ways (e.g. nested setters, proxies).
            ClassElement::PropertyDefinition(prop) => {
                !prop.decorators.is_empty() || (prop.r#static && prop.value.is_some())
            }
            // A static block runs arbitrary code during class creation and can
            // install setters or define static properties.
            ClassElement::StaticBlock(_) => true,
            ClassElement::TSIndexSignature(_) => false,
        })
    }

    /// Check if an expression contains setter or getter definitions (recursively).
    fn expression_has_setter_or_getter(expr: &Expression<'a>) -> bool {
        match expr {
            Expression::ObjectExpression(obj) => obj.properties.iter().any(|prop| match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    Self::expression_has_setter_or_getter(&p.value)
                }
                ObjectPropertyKind::MethodProperty(p) => p.kind.is_accessor(),
                ObjectPropertyKind::SpreadProperty(_) => false,
            }),
            Expression::ClassExpression(class) => Self::class_may_have_property_side_effects(class),
            _ => false,
        }
    }

    /// Initialize symbol value for function declarations.
    /// Function declarations always create fresh values (cannot alias another binding).
    pub fn init_function_declaration_symbol_value(
        id: Option<&BindingIdentifier<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Some(id) = id else { return };
        ctx.init_value(
            id.symbol_id(),
            None,
            FreshValueKind::Function,
            false,
            false,
            ValueOrigin::Other,
        );
    }

    /// Initialize symbol value for class declarations.
    /// Class declarations create fresh values, but classes with static setters
    /// are not considered fresh because property writes trigger setter side effects.
    pub fn init_class_declaration_symbol_value(class: &Class<'a>, ctx: &mut TraverseCtx<'a>) {
        let Some(id) = &class.id else { return };
        let kind = if Self::class_may_have_property_side_effects(class) {
            FreshValueKind::None
        } else {
            FreshValueKind::Class
        };
        let origin = match ctx.parent() {
            Ancestor::FunctionBodyStatements(_)
            | Ancestor::ProgramBody(_)
            | Ancestor::BlockStatementBody(_) => ValueOrigin::InitializedLocal,
            _ => ValueOrigin::Other,
        };
        ctx.init_value(id.symbol_id(), None, kind, false, false, origin);
    }

    fn is_for_statement_init(ctx: &TraverseCtx<'a>) -> bool {
        ctx.ancestor(1).is_parent_of_for_statement_left()
    }

    pub fn inline_identifier_reference(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::Identifier(ident) = expr else { return };
        let reference_id = ident.reference_id();
        let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id() else { return };
        let Some(symbol_value) = ctx.state.symbols.value(symbol_id) else {
            return;
        };
        if ident.name == "__proto__"
            && matches!(ctx.parent(), Ancestor::ObjectPropertyValue(prop) if *prop.shorthand())
        {
            return;
        }
        match &symbol_value.initialized_value {
            Some(InitializedValue::LocalAlias(name, source)) => {
                ctx.replace_identifier_read(ident, *name, *source);
            }
            Some(InitializedValue::Constant(constant))
                if symbol_value
                    .can_inline_initialized_constant(ctx.state.symbols.references(symbol_id)) =>
            {
                let new_expr = ctx.value_to_expr(expr.span(), constant.clone());
                ctx.replace_expression(expr, new_expr);
            }
            _ => {}
        }
    }
}
