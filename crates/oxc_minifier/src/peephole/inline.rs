use crate::generated::ancestor::Ancestor;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_syntax::{
    keyword::is_reserved_keyword,
    symbol::{SymbolFlags, SymbolId},
};

use crate::TraverseCtx;
use crate::symbol_value::{FreshValueKind, InitializedValue, SymbolValue, ValueOrigin};

use super::{InlineFunction, PeepholeOptimizations};

impl<'a> PeepholeOptimizations {
    // A hoisted local starts as undefined. Only fold an immediate read in
    // the first initializer, never a closure that can run after assignment.
    pub(super) fn fold_initial_var_read(
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Some(first) = decl.declarations.first_mut() else { return };
        let BindingPattern::BindingIdentifier(id) = &first.id else { return };
        let Some(Expression::CallExpression(call)) = &mut first.init else { return };
        let symbol = id.symbol_id();
        if ctx.is_tree_shake_only()
            || id.name == "arguments"
            || !Self::is_stable_binding(symbol, ctx)
            || !matches!(ctx.parent(), Ancestor::FunctionBody(f) if f.params().is_empty())
        {
            return;
        }
        for arg in &mut call.arguments {
            if let Argument::Identifier(read) = arg
                && ctx.scoping().get_reference(read.reference_id()).symbol_id() == Some(symbol)
            {
                let value = Expression::new_void_0(read.span, ctx);
                ctx.replace_expression(arg.to_expression_mut(), value);
            }
        }
    }

    pub fn init_symbol_value(decl: &mut VariableDeclarator<'a>, ctx: &mut TraverseCtx<'a>) {
        let Ancestor::VariableDeclarationDeclarations(declaration) = ctx.parent() else {
            unreachable!();
        };
        let declaration_kind = *declaration.kind();
        let BindingPattern::BindingIdentifier(ident) = &decl.id else { return };
        if let Some(Expression::ObjectExpression(object)) = &mut decl.init {
            Self::init_object_properties(ident, object, ctx);
        }
        let symbol_id = ident.symbol_id();
        // An absent initializer can imply `undefined`, but only explicit
        // constants establish the falsy fact.
        let init = decl.init.as_ref();
        let init_constant = init.and_then(|e| e.evaluate_value(ctx));
        let parent = ctx.ancestor(1);
        // `for (var x = 0 in y)` writes `x` on every iteration without a reference.
        let falsy_init = !parent.is_parent_of_for_statement_left()
            && init_constant.as_ref().is_some_and(Self::is_falsy_constant);
        // Exporting a declaration doesn't change whether it executes unconditionally.
        // A brace-less conditional, however, need not introduce its own scope.
        let is_body_statement = matches!(
            parent,
            Ancestor::ExportDeclarationDeclaration(_)
                | Ancestor::ProgramBody(_)
                | Ancestor::FunctionBodyStatements(_)
                | Ancestor::StaticBlockBody(_)
        );
        let is_var = declaration_kind.is_var();
        let is_straight_line = !declaration_kind.is_using()
            && (is_body_statement
                || (!is_var && matches!(parent, Ancestor::BlockStatementBody(_))));
        let value = if parent.is_parent_of_for_statement_left() {
            // Each iteration supplies the value for a for-in or for-of binding.
            None
        } else if let Some(Expression::Identifier(ident)) = init
            && init_constant.is_none()
            && is_straight_line
        {
            Self::local_alias(ident, symbol_id, ctx)
        } else if let Some(init) = init {
            if !is_var {
                init_constant.map(InitializedValue::Constant)
            } else if is_body_statement {
                Self::hoisted_var_value(symbol_id, ident.name, init, init_constant, ctx)
            } else {
                None
            }
        } else if !is_var || Self::bare_var_is_undefined(symbol_id, ctx) {
            Some(InitializedValue::Constant(ConstantValue::Undefined))
        } else {
            None
        };
        // A conditional `var` may still hold its previous value or hoisted
        // `undefined`, so its initializer alone cannot prove the binding fresh.
        let kind = if !is_var || is_body_statement {
            init.map_or(FreshValueKind::None, Self::fresh_value_kind)
        } else {
            FreshValueKind::None
        };
        let implicit_undefined =
            init.is_none_or(|init| Self::is_direct_implicit_undefined_alias(init, ctx));
        let origin =
            Self::declarator_origin(decl, declaration_kind, is_straight_line, symbol_id, ctx);
        if is_body_statement
            && matches!(
                init,
                Some(
                    Expression::ArrowFunctionExpression(_)
                        | Expression::FunctionExpression(_)
                        | Expression::ObjectExpression(_)
                )
            )
        {
            InlineFunction::initialize(ident, ctx);
        }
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

    pub(super) fn is_stable_primitive(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        match expr {
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::StringLiteral(_) => true,
            Expression::Identifier(id) => {
                let Some(source) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
                else {
                    return false;
                };
                ctx.scoping().symbol_scope_id(source) == ctx.current_scope_id()
                    && !ctx.state.symbols.references(source).has_writes()
                    && ctx
                        .state
                        .symbols
                        .value(source)
                        .and_then(SymbolValue::stable_primitive_type)
                        .is_some()
                    && id.name != "arguments"
                    && !is_reserved_keyword(id.name.as_str())
            }
            Expression::UnaryExpression(unary) => {
                !unary.operator.is_delete() && Self::is_stable_primitive(&unary.argument, ctx)
            }
            Expression::BinaryExpression(binary) => {
                !binary.operator.is_in()
                    && !binary.operator.is_instance_of()
                    && Self::is_stable_primitive(&binary.left, ctx)
                    && Self::is_stable_primitive(&binary.right, ctx)
            }
            Expression::LogicalExpression(logical) => {
                Self::is_stable_primitive(&logical.left, ctx)
                    && Self::is_stable_primitive(&logical.right, ctx)
            }
            Expression::ConditionalExpression(cond) => {
                Self::is_stable_primitive(&cond.test, ctx)
                    && Self::is_stable_primitive(&cond.consequent, ctx)
                    && Self::is_stable_primitive(&cond.alternate, ctx)
            }
            _ => false,
        }
    }

    fn local_alias(
        ident: &IdentifierReference<'a>,
        alias: SymbolId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<InitializedValue<'a>> {
        let symbols = &ctx.state.symbols;
        let references = symbols.usage(alias);
        if references.has_writes()
            || !references.has_reads()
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
            || (!ctx.current_scope_flags().is_strict_mode()
                && (symbols.is_implicitly_observable(source)
                    || Self::has_sloppy_alias_hazard(source, ctx)
                    || Self::has_sloppy_alias_hazard(alias, ctx)))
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

    pub(super) fn has_sloppy_alias_hazard(symbol: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let name = scoping.symbol_ident(symbol);
        ctx.state.body_frames.last().annex_b_functions.contains(&name)
            || match name.as_str() {
                "eval" | "arguments" => true,
                // CommonJS wrapper parameters can be written through mapped arguments.
                "exports" | "require" | "module" | "__filename" | "__dirname" => {
                    scoping.symbol_scope_id(symbol) == scoping.root_scope_id()
                }
                name => is_reserved_keyword(name),
            }
    }

    pub(super) fn is_stable_callee(base: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let Expression::Identifier(id) = base else { return false };
        let scoping = ctx.scoping();
        let Some(symbol) = scoping.get_reference(id.reference_id()).symbol_id() else {
            return false;
        };
        let flags = scoping.symbol_flags(symbol);
        (flags.is_function() || (flags.is_variable() && Self::is_initialized_local(symbol, ctx)))
            && Self::is_stable_binding(symbol, ctx)
    }

    pub(super) fn is_stable_binding(symbol: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        // Sloppy block functions can implicitly reassign an outer binding (Annex B).
        let scope = scoping.symbol_scope_id(symbol);
        let flags = scoping.scope_flags(scope);
        flags.is_strict_mode()
            && (!flags.is_top() || ctx.source_type().is_module())
            && !flags.contains_direct_eval()
            && scoping.symbol_redeclarations(symbol).is_empty()
            && !ctx.state.symbols.is_implicitly_observable(symbol)
            && !ctx.state.symbols.references(symbol).has_writes()
    }

    pub(super) fn is_initialized_local(source: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let body = ctx.current_hoist_scope_id();
        let flags = scoping.scope_flags(body);
        let scope = scoping.symbol_scope_id(source);
        if !(flags.is_function() || (flags.is_top() && !ctx.source_type().is_script()))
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

    /// A direct body declaration dominates later reads in the same activation.
    /// Reject earlier references because statement-list rewrites can revisit them.
    /// After a potentially observable statement, nested readers must themselves
    /// be unreachable before assignment, including through other hoisted functions.
    fn hoisted_var_value(
        symbol_id: SymbolId,
        name: Ident<'a>,
        init: &Expression<'a>,
        constant: Option<ConstantValue<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<InitializedValue<'a>> {
        let frame = ctx.state.body_frames.last();
        if constant.is_none()
            && (frame.hoisted_var_inlining_unsafe || !Self::is_stable_primitive(init, ctx))
        {
            return None;
        }
        let references = ctx.state.symbols.usage(symbol_id);
        if Self::is_script_root_scope(ctx)
            || ctx.current_scope_id() != frame.scope_id
            || !references.has_reads()
            || references.has_writes()
        {
            return None;
        }
        if !ctx.current_scope_flags().is_strict_mode() && frame.annex_b_functions.contains(&name) {
            return None;
        }
        let allow_local = !ctx.state.symbols.seen_references.has_bit(symbol_id.index())
            && !ctx.state.symbols.is_implicitly_observable(symbol_id)
            && Self::can_remove_unused_declarators(ctx);
        let allow_closure = !frame.hoisted_var_inlining_unsafe && !init.may_have_side_effects(ctx);
        let Some(constant) = constant else {
            return (allow_local && allow_closure)
                .then(|| InitializedValue::StablePrimitive(init.value_type(ctx)));
        };
        if allow_local && SymbolValue::can_inline_constant(&constant, references, None) {
            return (allow_closure || Self::only_reachable_after_init(symbol_id, ctx))
                .then_some(InitializedValue::Constant(constant));
        }
        if !allow_closure {
            return None;
        }
        if allow_local && Self::is_stable_primitive(init, ctx) {
            return Some(InitializedValue::StablePrimitive(init.value_type(ctx)));
        }
        ctx.scoping()
            .get_resolved_references(symbol_id)
            .filter(|read| read.is_read())
            .all(|read| Self::read_crosses_function_boundary(read.scope_id(), frame.scope_id, ctx))
            .then_some(InitializedValue::Constant(constant))
    }

    pub(super) fn only_reachable_after_init(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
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
                    || (!ctx.current_scope_flags().is_strict_mode()
                        && Self::has_sloppy_alias_hazard(owner, ctx))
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

    fn bare_var_is_undefined(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let scope = scoping.symbol_scope_id(symbol_id);
        if scope == scoping.root_scope_id() {
            return ctx.source_type().is_module();
        }
        let flags = scoping.scope_flags(scope);
        if !flags.is_function() {
            return false;
        }
        // init_value rejects redeclarations (including parameters) and direct eval.
        // Sloppy functions can also have implicit writes from Annex B block
        // functions, an implicit arguments object or reads shadowed by with.
        if flags.is_strict_mode() {
            return true;
        }
        !Self::has_sloppy_alias_hazard(symbol_id, ctx)
            && !scoping.get_resolved_references(symbol_id).any(|reference| {
                scoping
                    .scope_ancestors(reference.scope_id())
                    .take_while(|&id| id != scope)
                    .any(|id| scoping.scope_flags(id).is_with())
            })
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
            Expression::ObjectExpression(obj) if !Self::object_has_accessors(obj, true) => {
                FreshValueKind::Object
            }
            Expression::ClassExpression(class) if Self::class_is_fresh(class) => {
                FreshValueKind::Class
            }
            _ => FreshValueKind::None,
        }
    }

    /// A setter can run code and a getter-only property can throw on strict writes.
    /// Only the outer literal's `__proto__` changes the prototype of the binding.
    fn object_has_accessors(obj: &ObjectExpression<'a>, check_prototype: bool) -> bool {
        obj.properties.iter().any(|prop| match prop {
            ObjectPropertyKind::ObjectProperty(p) => {
                (check_prototype && p.key.is_specific_literal_name("__proto__"))
                    || match &p.value {
                        Expression::ObjectExpression(nested) => {
                            Self::object_has_accessors(nested, false)
                        }
                        Expression::ClassExpression(class) => !Self::class_is_fresh(class),
                        _ => false,
                    }
            }
            ObjectPropertyKind::MethodProperty(p) => p.kind.is_accessor(),
            ObjectPropertyKind::SpreadProperty(_) => false,
        })
    }

    /// Inheritance, decorators and static initialization can install accessors
    /// or replace the constructor, making later property writes observable.
    fn class_is_fresh(class: &Class<'a>) -> bool {
        class.heritage.is_none()
            && class.decorators.is_empty()
            && !class.body.body.iter().any(|element| match element {
                _ if element.has_decorator() => true,
                ClassElement::MethodDefinition(method) => {
                    method.r#static && method.kind.is_accessor()
                }
                ClassElement::AccessorProperty(prop) => prop.r#static,
                ClassElement::PropertyDefinition(prop) => prop.r#static && prop.value.is_some(),
                ClassElement::StaticBlock(_) => true,
                ClassElement::TSIndexSignature(_) => false,
            })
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
        let kind =
            if Self::class_is_fresh(class) { FreshValueKind::Class } else { FreshValueKind::None };
        let origin = match ctx.parent() {
            Ancestor::FunctionBodyStatements(_)
            | Ancestor::ProgramBody(_)
            | Ancestor::BlockStatementBody(_) => ValueOrigin::InitializedLocal,
            _ => ValueOrigin::Other,
        };
        ctx.init_value(id.symbol_id(), None, kind, false, false, origin);
    }

    pub fn inline_identifier_reference(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::Identifier(ident) = expr else { return };
        let reference_id = ident.reference_id();
        let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id() else { return };
        let Some(symbol_value) = ctx.state.symbols.value(symbol_id) else {
            return;
        };
        let shorthand =
            matches!(ctx.parent(), Ancestor::ObjectPropertyValue(prop) if *prop.shorthand());
        if ident.name == "__proto__" && shorthand {
            return;
        }
        match &symbol_value.initialized_value {
            Some(InitializedValue::LocalAlias(name, source)) => {
                ctx.replace_identifier_read(ident, *name, *source);
            }
            Some(InitializedValue::Constant(constant)) => {
                let references = ctx.state.symbols.references(symbol_id);
                let retained_name_len = Self::retained_name_len(symbol_id, ident.name, ctx);
                let published = matches!(constant, ConstantValue::String(_))
                    && retained_name_len.is_none()
                    && ctx.state.symbols.string_unlock_reads.contains(&reference_id)
                    && symbol_value.can_inline_constant_binding(references);
                if !published
                    && !symbol_value.can_inline_initialized_constant(
                        references,
                        // A shorthand property keeps printing the name as its key.
                        retained_name_len.map(|len| {
                            if shorthand {
                                0
                            } else {
                                let needs_parens = matches!(
                                    ctx.parent(),
                                    Ancestor::BinaryExpressionLeft(parent)
                                        if *parent.operator()
                                            == oxc_syntax::operator::BinaryOperator::Exponential
                                );
                                len.saturating_sub(usize::from(needs_parens))
                            }
                        }),
                    )
                {
                    return;
                }
                let new_expr = ctx.value_to_expr(ident.span, constant.clone());
                new_expr.set_node_id(ident.node_id());
                ctx.replace_expression(expr, new_expr);
            }
            _ => {}
        }
    }

    /// For a binding whose declaration stays in the output whatever its
    /// references, the length its name is expected to print with; `None` when
    /// the declaration can be removed. Export declarations and Script globals
    /// keep their names unless top-level mangling is forced on a Script, while
    /// other bindings, such as an exported local (`export { a as name }`), can
    /// be renamed, so count them as one byte.
    pub(super) fn retained_name_len(
        symbol_id: SymbolId,
        name: Ident<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<usize> {
        let symbols = &ctx.state.symbols;
        if !symbols.is_implicitly_observable(symbol_id) {
            return None;
        }
        // Exported declaration names and Script-root names cannot be changed by
        // the mangler. Other retained bindings may be shortened after
        // compression, so use one byte as the conservative name length.
        let scoping = ctx.scoping();
        let keeps_name = symbols.is_exported_declaration(symbol_id)
            || (ctx.source_type().is_script()
                && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id());
        Some(if keeps_name { name.len() } else { 1 })
    }
}
