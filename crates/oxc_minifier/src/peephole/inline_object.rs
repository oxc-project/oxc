use rustc_hash::FxHashMap;

use oxc_ast::{StaticPropertyName, ast::*};
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, IsLiteralValue},
    side_effects::MayHaveSideEffects,
};
use oxc_syntax::number::ToJsString;

use super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor, symbol_value::FreshValueKind};

#[derive(Default)]
pub struct ObjectReads<'a> {
    state: ReadState,
    references: usize,
    properties: FxHashMap<StaticPropertyName<'a>, bool>,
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
        let mut literal = true;
        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else { return };
            if property.value.is_function() {
                return;
            }
            literal = literal && property.is_literal_value(false, ctx);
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
            self.properties.entry(key).or_insert(false);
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
            let ObjectPropertyKind::ObjectProperty(property) = property else { return None };
            let name = property.key.literal_name()?;
            if name == "__proto__" || property.value.may_have_side_effects(ctx) {
                return None;
            }
            if let Some(defined) = self.properties.get_mut(&name) {
                property.value.evaluate_value(ctx)?;
                *defined = true;
            }
        }
        self.properties.values().all(|defined| *defined).then_some(())
    }

    fn prune_properties(&self, object: &mut ObjectExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        object.properties.retain(|property| {
            let ObjectPropertyKind::ObjectProperty(property) = property else { unreachable!() };
            let name = property.key.literal_name().unwrap();
            if self.properties.contains_key(&name) {
                return true;
            }
            ctx.drop_expression(&property.value);
            ctx.notice_change();
            false
        });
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

    pub(super) fn visit_object_member(expr: &Expression<'a>, ctx: &mut TraverseCtx<'a>) {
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
        if matches!(object.state, ReadState::Collecting { .. })
            && let Some(name) = Self::object_member_key(member)
        {
            object.record_reference([name]);
        }
    }

    pub(super) fn init_object_properties(
        ident: &BindingIdentifier<'a>,
        object: &mut ObjectExpression<'a>,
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
        let literal = object.is_literal_value(false, ctx);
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
                && !Self::only_reachable_after_init(symbol_id, ctx))
            || reads.resolve(object, ctx).is_none()
        {
            return;
        }

        reads.prune_properties(object, ctx);
    }
}
