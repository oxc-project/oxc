use rustc_hash::FxHashMap;

use oxc_allocator::TakeIn;
use oxc_ast::{StaticPropertyName, ast::*};
use oxc_ast_visit::{Visit, walk};
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, IsLiteralValue},
    side_effects::MayHaveSideEffects,
};
use oxc_span::GetSpan;
use oxc_syntax::number::ToJsString;
use oxc_syntax::scope::{ScopeFlags, ScopeId};

use super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor, symbol_value::FreshValueKind};

/// Scope IDs of every function, arrow, class, and static block nested anywhere
/// in an object literal. Code inside them runs only through a value the
/// literal creates, so it cannot execute before the declarator initializes.
fn nested_function_scopes(object: &ObjectExpression<'_>) -> Vec<ScopeId> {
    struct NestedScopes(Vec<ScopeId>);

    impl<'a> Visit<'a> for NestedScopes {
        fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
            if let Some(scope_id) = it.scope_id.get() {
                self.0.push(scope_id);
            }
            walk::walk_function(self, it, flags);
        }

        fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
            if let Some(scope_id) = it.scope_id.get() {
                self.0.push(scope_id);
            }
            walk::walk_arrow_function_expression(self, it);
        }

        fn visit_class(&mut self, it: &Class<'a>) {
            if let Some(scope_id) = it.scope_id.get() {
                self.0.push(scope_id);
            }
            walk::walk_class(self, it);
        }

        fn visit_static_block(&mut self, it: &StaticBlock<'a>) {
            if let Some(scope_id) = it.scope_id.get() {
                self.0.push(scope_id);
            }
            walk::walk_static_block(self, it);
        }
    }

    let mut scopes = NestedScopes(vec![]);
    scopes.visit_object_expression(object);
    scopes.0
}

#[derive(Default)]
pub struct ObjectReads<'a> {
    state: ReadState,
    references: usize,
    properties: FxHashMap<StaticPropertyName<'a>, Property<'a>>,
}

#[derive(Default)]
enum ReadState {
    Collecting {
        literal: bool,
    },
    Ready,
    #[default]
    Finished,
}

#[derive(Default)]
struct Property<'a> {
    reads: usize,
    state: PropertyState<'a>,
}

#[derive(Default)]
enum PropertyState<'a> {
    #[default]
    Unresolved,
    Constant(ConstantValue<'a>),
    Retained,
}

impl<'a> ObjectReads<'a> {
    fn register(
        ident: &BindingIdentifier<'a>,
        object: &ObjectExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol_id = ident.symbol_id();
        let usage = ctx.state.symbols.usage(symbol_id);
        if object.properties.is_empty()
            || ctx.is_tree_shake_only()
            || !usage.has_reads()
            || usage.has_writes()
            || usage.has_only_member_write_target_reads()
            || ctx.state.symbols.is_implicitly_observable(symbol_id)
            || !matches!(
                ctx.ancestor(1),
                Ancestor::ProgramBody(_)
                    | Ancestor::FunctionBodyStatements(_)
                    | Ancestor::StaticBlockBody(_)
            )
            || !PeepholeOptimizations::can_remove_unused_declarators(ctx)
            || !ctx.scoping().symbol_redeclarations(symbol_id).is_empty()
        {
            return;
        }
        let mut has_candidate = false;
        let mut literal = true;
        for property in &object.properties {
            match property {
                ObjectPropertyKind::ObjectProperty(prop) => {
                    has_candidate |= match &prop.value {
                        Expression::FunctionExpression(_) => false,
                        Expression::ArrowFunctionExpression(_) => object.properties.len() > 1,
                        _ => true,
                    };
                }
                ObjectPropertyKind::MethodProperty(method) if !method.kind.is_accessor() => {}
                _ => return,
            }
            literal = literal && property.is_literal_value(true, ctx);
        }
        if !has_candidate {
            return;
        }
        ctx.state.symbols.object_reads.insert(
            symbol_id,
            Self { state: ReadState::Collecting { literal }, ..Self::default() },
        );
    }

    fn for_reference<'ctx>(
        ident: &IdentifierReference<'a>,
        ctx: &'ctx mut TraverseCtx<'a>,
    ) -> Option<&'ctx mut Self> {
        let symbol_id = ctx.scoping().get_reference(ident.reference_id()).symbol_id()?;
        if ctx.state.symbols.value(symbol_id)?.kind != FreshValueKind::Object
            || PeepholeOptimizations::is_delete_argument(ctx)
        {
            return None;
        }
        let is_module = ctx.source_type().is_module();
        let object = ctx.state.symbols.object_reads.get_mut(&symbol_id)?;
        if matches!(object.state, ReadState::Collecting { .. })
            && !is_module
            && ctx
                .ancestry
                .ancestors()
                .any(|ancestor| matches!(ancestor, Ancestor::WithStatementBody(_)))
        {
            return None;
        }
        Some(object)
    }

    fn record_reference(&mut self, keys: impl IntoIterator<Item = StaticPropertyName<'a>>) {
        self.references += 1;
        for key in keys {
            self.properties.entry(key).or_default().reads += 1;
        }
    }

    fn reset(&mut self, state: ReadState) {
        self.state = state;
        self.references = 0;
        self.properties.clear();
    }

    pub(super) fn finish_pass(ctx: &mut TraverseCtx<'a>) {
        let scoping = ctx.scoping.scoping();
        let mut revisit = false;
        ctx.state.symbols.object_reads.retain(|&symbol_id, object| {
            let references = scoping.get_resolved_reference_ids(symbol_id).len();
            if references == 0 {
                return false;
            }
            let ReadState::Collecting { literal } = object.state else {
                object.reset(ReadState::Finished);
                return true;
            };
            if object.references == references {
                revisit |= literal;
                object.state = ReadState::Ready;
            } else {
                object.reset(ReadState::Collecting { literal });
            }
            true
        });
        if revisit {
            ctx.notice_change();
        }
    }

    fn resolve(&mut self, object: &ObjectExpression<'a>, ctx: &TraverseCtx<'a>) -> Option<()> {
        for property in &object.properties {
            let name = property.key()?.literal_name()?;
            if name == "__proto__" || property.may_have_side_effects(ctx) {
                return None;
            }
            if let Some(entry) = self.properties.get_mut(&name) {
                let value = &property.as_property()?.value;
                entry.state = match value {
                    Expression::ArrowFunctionExpression(_) => PropertyState::Retained,
                    _ => PropertyState::Constant(value.evaluate_value(ctx)?),
                };
            }
        }
        self.properties
            .values()
            .all(|entry| !matches!(entry.state, PropertyState::Unresolved))
            .then_some(())
    }

    fn plan_rewrites(&mut self) -> bool {
        let mut retain_object = false;
        for (name, property) in &mut self.properties {
            if !property.should_inline(name.as_js_str().len()) {
                property.state = PropertyState::Retained;
                retain_object = true;
            }
        }
        retain_object
    }

    fn replacement(&self, key: &StaticPropertyName<'a>) -> Option<ConstantValue<'a>> {
        match &self.properties.get(key)?.state {
            PropertyState::Constant(value) => Some(value.clone()),
            PropertyState::Unresolved | PropertyState::Retained => None,
        }
    }

    fn prune_properties(&self, object: &mut ObjectExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        object.properties.retain(|property| {
            let name = property.key().and_then(PropertyKey::literal_name).unwrap();
            if self
                .properties
                .get(&name)
                .is_some_and(|entry| matches!(entry.state, PropertyState::Retained))
            {
                return true;
            }
            ctx.drop_object_property(property);
            false
        });
    }
}

impl Property<'_> {
    fn should_inline(&self, key_len: usize) -> bool {
        let PropertyState::Constant(value) = &self.state else { return false };
        if self.reads == 1 {
            return true;
        }
        let access_size = key_len + 2;
        let budget = access_size + 2 * access_size / (self.reads - 1);
        match value {
            ConstantValue::String(value) => {
                PeepholeOptimizations::is_escaped_template_literal_shorter(*value, budget - 1)
            }
            ConstantValue::Number(value) => {
                PeepholeOptimizations::number_literal_source_len(*value)
                    .is_some_and(|len| len <= budget)
            }
            ConstantValue::BigInt(_) => false,
            ConstantValue::Null => budget >= 4,
            ConstantValue::Undefined => budget >= 6,
            ConstantValue::Boolean(_) => true,
        }
    }
}

impl<'a> PeepholeOptimizations {
    fn object_member_key(member: &MemberExpression<'a>) -> Option<StaticPropertyName<'a>> {
        match member {
            MemberExpression::ComputedMemberExpression(computed)
                if let Expression::NumericLiteral(number) = &computed.expression =>
            {
                Some(StaticPropertyName::Owned(number.value.to_js_compact_str()))
            }
            _ => member.static_property_info().map(|(_, name)| name.into()),
        }
    }

    /// `({ a: 1, b: 2 }).b` → `2`
    pub(super) fn try_fold_object_property_access(
        member: &mut MemberExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let name = Self::object_member_key(member)?;
        let Expression::ObjectExpression(object) = member.object_mut() else { return None };
        if name == "__proto__" || matches!(ctx.parent(), Ancestor::DecoratorExpression(_)) {
            return None;
        }

        // The last definition wins. Only its value will still be evaluated.
        let mut value = None;
        for property in object.properties.iter_mut().rev() {
            let key = property.key()?.literal_name()?;
            if value.is_none() && key == name {
                let ObjectPropertyKind::ObjectProperty(prop) = property else { return None };
                value = Some(&mut prop.value);
            } else if property.may_have_side_effects(ctx) {
                return None;
            }
        }
        let value = value?;
        // An anonymous function or class gets its name from the property key.
        if value.is_anonymous_function_definition() || Self::should_keep_indirect_access(value, ctx)
        {
            return None;
        }
        Some(value.take_in(ctx))
    }

    pub(super) fn visit_object_member(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if ctx.state.symbols.object_reads.is_empty() {
            return;
        }
        let member = match expr {
            Expression::ChainExpression(chain) => chain.expression.as_member_expression(),
            _ => expr.as_member_expression(),
        };
        let Some(member) = member else { return };
        let Expression::Identifier(ident) = member.object() else { return };
        let Some(object) = ObjectReads::for_reference(ident, ctx) else { return };
        let Some(name) = Self::object_member_key(member) else { return };
        match object.state {
            ReadState::Finished => {}
            ReadState::Collecting { .. } => object.record_reference([name]),
            ReadState::Ready => {
                if let Some(value) = object.replacement(&name) {
                    let replacement = ctx.value_to_expr(expr.span(), value);
                    ctx.replace_expression(expr, replacement);
                }
            }
        }
    }

    pub(super) fn init_object_properties(
        ident: &BindingIdentifier<'a>,
        object: &mut ObjectExpression<'a>,
        declaration_kind: VariableDeclarationKind,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol_id = ident.symbol_id();
        let Some(reads) = ctx.state.symbols.object_reads.get(&symbol_id) else {
            ObjectReads::register(ident, object, ctx);
            return;
        };
        if matches!(reads.state, ReadState::Finished | ReadState::Collecting { literal: true }) {
            return;
        }
        let literal = object.is_literal_value(true, ctx);
        if !literal || !matches!(reads.state, ReadState::Ready) {
            let reads = ctx.state.symbols.object_reads.get_mut(&symbol_id).unwrap();
            reads.reset(ReadState::Collecting { literal });
            return;
        }
        let stored = ctx.state.symbols.object_reads.get_mut(&symbol_id).unwrap();
        let mut reads = std::mem::take(stored);
        let frame = ctx.state.body_frames.last();
        if ctx.state.symbols.seen_references.has_bit(symbol_id.index())
            || frame.annex_b_functions.contains(&ident.name)
            || (frame.hoisted_var_inlining_unsafe
                && !Self::only_reachable_after_init(
                    symbol_id,
                    &nested_function_scopes(object),
                    !declaration_kind.is_var(),
                    ctx,
                ))
            || reads.resolve(object, ctx).is_none()
        {
            return;
        }

        let retain_object = reads.plan_rewrites();
        if retain_object {
            reads.prune_properties(object, ctx);
        }
        ctx.state.symbols.object_reads.insert(symbol_id, reads);
    }
}
