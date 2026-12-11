use crate::generated::ancestor::Ancestor;
use oxc_ast::ast::*;
use oxc_ecmascript::constant_evaluation::{ConstantEvaluation, ConstantValue};
use oxc_span::GetSpan;
use oxc_syntax::symbol::SymbolId;

use crate::TraverseCtx;
use crate::symbol_value::{FreshValueKind, ValueOrigin};

use super::{PeepholeOptimizations, normalize::Normalize};

impl<'a> PeepholeOptimizations {
    /// Seed parameter constants before traversing an immediately invoked function.
    /// The arguments stay at the call site, preserving their evaluation order.
    pub fn init_iife_parameter_values(call: &CallExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        let params = match &call.callee {
            Expression::ArrowFunctionExpression(arrow) => &arrow.params,
            Expression::FunctionExpression(function) => {
                // Sloppy functions expose mapped arguments and caller introspection.
                // A referenced function name can escape or recurse with other arguments.
                if !ctx.scoping().scope_flags(function.scope_id()).is_strict_mode()
                    || function
                        .id
                        .as_ref()
                        .is_some_and(|id| !ctx.scoping().symbol_is_unused(id.symbol_id()))
                {
                    return;
                }
                &function.params
            }
            _ => return,
        };
        if params.items.is_empty()
            || params.rest.is_some()
            || params
                .items
                .iter()
                .any(|param| !param.pattern.is_binding_identifier() || param.initializer.is_some())
            || call.arguments.iter().any(Argument::is_spread)
        {
            return;
        }
        for (param, argument) in params.items.iter().zip(&call.arguments) {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
            let symbol_id = id.symbol_id();
            // A body declaration can replace a parameter before its first read.
            if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
                continue;
            }
            if let Some(value) = argument.to_expression().evaluate_value(ctx) {
                // `init_value` and its consumers reject direct eval and writes,
                // including writes from nested closures.
                ctx.init_value(
                    symbol_id,
                    Some(value),
                    FreshValueKind::None,
                    false,
                    false,
                    ValueOrigin::IifeArgument,
                );
            }
        }
    }

    pub fn init_symbol_value(decl: &VariableDeclarator<'a>, ctx: &mut TraverseCtx<'a>) {
        let Ancestor::VariableDeclarationDeclarations(declaration) = ctx.parent() else {
            unreachable!();
        };
        let declaration_kind = *declaration.kind();
        let BindingPattern::BindingIdentifier(ident) = &decl.id else { return };
        let Some(symbol_id) = ident.symbol_id.get() else { return };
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
        let value = if Self::is_for_statement_init(ctx) {
            // for-statement initializers have their value set by the for statement itself.
            None
        } else if declaration_kind.is_var()
            && decl.init.is_some()
            && !Self::is_hoisted_var_inlineable(symbol_id, declaration_in_body_statement_list, ctx)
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
            decl.init.as_ref().map_or(Some(ConstantValue::Undefined), |_| init_constant)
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
        let origin = Self::inert_constructor_origin(
            decl,
            declaration_kind,
            is_body_statement,
            symbol_id,
            ctx,
        );
        ctx.init_value(symbol_id, value, kind, falsy_init, implicit_undefined, origin);
    }

    /// Only direct body statements give traversal order the same meaning as execution order.
    fn inert_constructor_origin(
        decl: &VariableDeclarator<'a>,
        declaration_kind: VariableDeclarationKind,
        is_body_statement: bool,
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> ValueOrigin {
        let Some(Expression::ClassExpression(class)) = &decl.init else {
            return ValueOrigin::Other;
        };
        let body_scope = ctx.state.body_frames.last().scope_id;
        if ctx.current_scope_id() != body_scope
            || ctx.scoping().symbol_scope_id(symbol_id) != body_scope
            || !is_body_statement
            || declaration_kind.is_using()
            || Self::is_script_root_scope(ctx)
            || !ctx.scoping().symbol_redeclarations(symbol_id).is_empty()
        {
            return ValueOrigin::Other;
        }
        // Check heritage at the initializer, while only earlier facts are available.
        // This builds the proof one superclass at a time, so a cycle cannot seed a fact.
        if !Self::class_construction_is_inert(class, ctx) {
            return ValueOrigin::Other;
        }
        ValueOrigin::InertClass { derived: class.heritage.is_some() }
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
                Ancestor::ProgramBody(_) | Ancestor::FunctionBodyStatements(_) => return true,
                _ => return false,
            }
        }
        false
    }

    /// Predicate for inlining a hoisted `var x = <literal>;`. True when no read
    /// can observe `x` as its hoisted `undefined`:
    /// - the declarator sits at the current body's top scope and that body is
    ///   still in its declarative prelude;
    /// - the declaration is a direct body statement-list item rather than a
    ///   conditional, loop, or other nested statement position;
    /// - it has an initializer (initializer-less vars use the simpler predicate
    ///   below because they are `undefined` both before and after the declaration);
    /// - script-mode top-level vars are excluded (they alias the global object);
    /// - at program scope, if the module loads any other module (`import`,
    ///   `export … from`, `export * from`), skip: a cyclic importer can call
    ///   into our exports and observe any var our exported functions/classes
    ///   close over, regardless of export status;
    /// - every read sits inside a nested function/arrow body (the gap
    ///   `substitute_single_use_symbol` can't reach). Multiple such reads are
    ///   fine: the prelude check proves none observes the hoisted `undefined`,
    ///   so the value is constant at every read, and the small-value rule /
    ///   write-count guard in `inline_identifier_reference` decide whether each
    ///   read actually folds (e.g. a write-once falsy flag read by `if (flag)`
    ///   throughout — the Svelte/Vue `hydrating` shape, #14001).
    ///
    /// Limitation: the constant is recorded here at the declarator's exit, so a
    /// reader in a function declared *before* the var in source order has
    /// already been visited and won't be inlined. Safe but suboptimal; the
    /// common "flag declared at the top" pattern is unaffected.
    fn is_hoisted_var_inlineable(
        symbol_id: SymbolId,
        declaration_in_body_statement_list: bool,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        if !declaration_in_body_statement_list || Self::is_script_root_scope(ctx) {
            return false;
        }
        // `hoisted_var_inlining_unsafe` is set by a preceding non-declarative
        // statement. The program root additionally starts unsafe when the module
        // has loaders (see `enter_program`), covering the cyclic-import gate.
        let frame = ctx.state.body_frames.last();
        if frame.hoisted_var_inlining_unsafe || ctx.current_scope_id() != frame.scope_id {
            return false;
        }
        // At least one read, and every read crosses a function boundary.
        let mut reads = ctx.scoping().get_resolved_references(symbol_id).filter(|r| r.is_read());
        let Some(first) = reads.next() else { return false };
        if !Self::read_crosses_function_boundary(first.scope_id(), frame.scope_id, ctx) {
            return false;
        }
        reads.all(|read| Self::read_crosses_function_boundary(read.scope_id(), frame.scope_id, ctx))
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
        let Some(symbol_id) = id.symbol_id.get() else { return };
        ctx.init_value(symbol_id, None, FreshValueKind::Function, false, false, ValueOrigin::Other);
    }

    /// Initialize symbol value for class declarations.
    /// Class declarations create fresh values, but classes with static setters
    /// are not considered fresh because property writes trigger setter side effects.
    pub fn init_class_declaration_symbol_value(class: &Class<'a>, ctx: &mut TraverseCtx<'a>) {
        let Some(id) = &class.id else { return };
        let Some(symbol_id) = id.symbol_id.get() else { return };
        let kind = if Self::class_may_have_property_side_effects(class) {
            FreshValueKind::None
        } else {
            FreshValueKind::Class
        };
        ctx.init_value(symbol_id, None, kind, false, false, ValueOrigin::Other);
    }

    fn is_for_statement_init(ctx: &TraverseCtx<'a>) -> bool {
        ctx.ancestor(1).is_parent_of_for_statement_left()
    }

    pub fn inline_identifier_reference(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::Identifier(ident) = expr else { return };
        // `delete x` on a binding is not a value read: sloppy-mode `DeleteBinding`
        // returns `false` for a declared binding, while `delete <constant>` returns
        // `true`. Inlining would change that result.
        if Normalize::is_unary_delete_ancestor(ctx.ancestors()) {
            return;
        }
        let reference_id = ident.reference_id();
        let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id() else { return };
        let Some(symbol_value) = ctx.state.symbols.value(symbol_id) else {
            return;
        };
        if !symbol_value.can_inline_initialized_constant(ctx.state.symbols.references(symbol_id)) {
            return;
        }
        let constant = symbol_value.initialized_constant.as_ref().unwrap();
        let new_expr = ctx.value_to_expr(expr.span(), constant.clone());
        ctx.replace_expression(expr, new_expr);
    }
}
