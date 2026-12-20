use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::TakeIn;
use oxc_ast::{StaticPropertyName, ast::*};
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, IsLiteralValue},
    side_effects::MayHaveSideEffects,
};
use oxc_semantic::Scoping;
use oxc_span::GetSpan;
use oxc_str::Ident;
use oxc_syntax::{number::ToJsString, symbol::SymbolId};

use super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor, symbol_value::FreshValueKind};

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
        all_direct_calls: bool,
    },
    Ready {
        dispatch: bool,
    },
    // All keys and destination scopes were checked at the end of the last pass.
    DispatchReady,
    // The table initializer still matches. Rewrite every call until exit_program.
    DispatchActive,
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
    Function(Ident<'a>, SymbolId),
    Retained,
}

// Include parameter initializers and nested arrows. Conservatively
// reject nested functions with their own receiver too.
struct ReceiverUse(bool);

impl VisitJs<'_> for ReceiverUse {
    fn visit_this_expression(&mut self, _: &ThisExpression) {
        self.0 = true;
    }

    fn visit_super(&mut self, _: &Super) {
        self.0 = true;
    }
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
            Self {
                state: ReadState::Collecting { literal, all_direct_calls: true },
                ..Self::default()
            },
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

    pub(super) fn finish_pass(program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        let scoping = ctx.scoping.scoping();
        let mut revisit = false;
        let mut dispatch_candidate = false;
        ctx.state.symbols.object_reads.retain(|&symbol_id, object| {
            let references = scoping.get_resolved_reference_ids(symbol_id).len();
            if references == 0 {
                return false;
            }
            let ReadState::Collecting { literal, all_direct_calls } = object.state else {
                object.reset(ReadState::Finished);
                return true;
            };
            if object.references == references {
                revisit |= literal;
                let dispatch = !literal
                    && all_direct_calls
                    && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id();
                dispatch_candidate |= dispatch;
                object.state = ReadState::Ready { dispatch };
            } else {
                object.reset(ReadState::Collecting { literal, all_direct_calls: true });
            }
            true
        });
        if dispatch_candidate {
            revisit |= Self::plan_dispatch_reads(program, ctx);
        }
        if revisit {
            ctx.notice_change();
        }
    }

    /// A hoisted exported reader can run before the table is initialized. Only
    /// cross a prefix that cannot call out, suspend or throw, in a module
    /// without dependencies (including imports following the declaration).
    #[cold]
    fn plan_dispatch_reads(program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        if !ctx.source_type().is_module()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
            || PeepholeOptimizations::module_has_loaders(program)
        {
            return false;
        }

        // A present entry is a stable declaration. Its body is taken
        // from this map once, on the first read of any alias.
        let mut functions = FxHashMap::default();
        for (index, stmt) in program.body.iter_mut().enumerate() {
            match stmt {
                Statement::EmptyStatement(_) => {}
                Statement::FunctionDeclaration(f) => {
                    let Some(id) = &f.id else { break };
                    let symbol = id.symbol_id();
                    if f.r#async
                        || f.generator
                        || ctx.state.symbols.references(symbol).has_writes()
                        || ctx.state.symbols.is_implicitly_observable(symbol)
                        || ctx.state.symbols.function_is_dead(symbol)
                        || !ctx.scoping().symbol_redeclarations(symbol).is_empty()
                    {
                        break;
                    }
                    functions.insert(symbol, Some(&**f));
                }
                Statement::ExpressionStatement(stmt) => {
                    let safe_write = |expr| Self::is_inert_function_write(expr, &functions, ctx);
                    let safe = match &stmt.expression {
                        Expression::SequenceExpression(seq) => {
                            seq.expressions.iter().all(safe_write)
                        }
                        expr => safe_write(expr),
                    };
                    if !safe {
                        break;
                    }
                }
                Statement::VariableDeclaration(decl) => {
                    let Some(first) = decl.declarations.first_mut() else { break };
                    let BindingPattern::BindingIdentifier(binding) = &first.id else { break };
                    let Some(Expression::ObjectExpression(table)) = &mut first.init else { break };
                    let symbol = binding.symbol_id();
                    // Scoping is flushed after exit_program. Don't plan from
                    // a read set which has already lost references this pass.
                    if ctx.state.symbols.references(symbol).has_writes()
                        || ctx.state.symbols.member_write_effect(symbol).is_hazardous()
                        || ctx
                            .scoping()
                            .get_resolved_reference_ids(symbol)
                            .iter()
                            .any(|id| ctx.state.pass_changes.removed_references.has_bit(id.index()))
                    {
                        break;
                    }
                    let Some(stored) = ctx.state.symbols.object_reads.get_mut(&symbol) else {
                        break;
                    };
                    if !matches!(stored.state, ReadState::Ready { dispatch: true }) {
                        break;
                    }
                    if stored
                        .resolve_dispatch(table, &mut functions, symbol, ctx.scoping.scoping())
                        .is_none()
                    {
                        // An initializer may still fold to a literal next pass.
                        for entry in stored.properties.values_mut() {
                            entry.state = PropertyState::Unresolved;
                        }
                        break;
                    }
                    stored.state = ReadState::DispatchReady;
                    if table.properties.len() > stored.properties.len() {
                        let reads = std::mem::take(stored);
                        reads.prune_properties(table, ctx);
                        ctx.state.symbols.object_reads.insert(symbol, reads);
                        // Pruning can leave handlers referenced only by their
                        // property writes. Retry writes before declarations
                        // to avoid a whole-program pass for dead handlers.
                        for stmt in program.body[..index].iter_mut().rev() {
                            match stmt {
                                Statement::ExpressionStatement(_) => {
                                    PeepholeOptimizations::try_fold_expression_stmt(stmt, ctx);
                                }
                                Statement::FunctionDeclaration(_) => {
                                    PeepholeOptimizations::remove_unused_function_declaration(
                                        stmt, ctx,
                                    );
                                }
                                _ => {}
                            }
                        }
                    }
                    return true;
                }
                _ => break,
            }
        }
        false
    }

    // No code in this prefix can have exposed or modified the prototype
    // of the freshly declared function, so a plain data write is inert.
    fn is_inert_function_write(
        expr: &Expression<'a>,
        functions: &FxHashMap<SymbolId, Option<&Function<'a>>>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let Expression::AssignmentExpression(assign) = expr else { return false };
        let AssignmentTarget::StaticMemberExpression(member) = &assign.left else { return false };
        let Expression::Identifier(base) = &member.object else { return false };
        let Some(id) = ctx.scoping().get_reference(base.reference_id()).symbol_id() else {
            return false;
        };
        functions.contains_key(&id)
            && !ctx.state.symbols.member_write_effect(id).is_hazardous()
            && assign.operator.is_assign()
            && assign.right.is_function()
            && !matches!(member.property.name.as_str(), "__proto__" | "prototype")
            && !PeepholeOptimizations::member_write_key_denied(
                &assign.left,
                FreshValueKind::Function,
            )
    }

    fn resolve_dispatch(
        &mut self,
        table: &ObjectExpression<'a>,
        functions: &mut FxHashMap<SymbolId, Option<&Function<'a>>>,
        symbol: SymbolId,
        scoping: &Scoping,
    ) -> Option<()> {
        // Bound the cross product of keys and read scopes.
        const MAX_BINDING_CHECKS: usize = 4096;
        if self.references.saturating_mul(self.properties.len()) > MAX_BINDING_CHECKS {
            return None;
        }
        let mut keys = FxHashSet::default();
        for prop in &table.properties {
            let prop = prop.as_property()?;
            let key = prop.key.literal_name()?;
            let entry = self.properties.get_mut(&key);
            let key_len = key.as_js_str().len();
            if prop.key.is_computed() || key == "__proto__" || !keys.insert(key) {
                return None;
            }
            let Expression::Identifier(id) = &prop.value else {
                // A single-use handler may already have been inlined here.
                if entry.is_some() || !prop.value.is_function() {
                    return None;
                }
                continue;
            };
            let target = scoping.get_reference(id.reference_id()).symbol_id()?;
            let function = functions.get_mut(&target)?;
            let Some(entry) = entry else { continue };
            // A short alias for a long unmangled name can grow repeated calls.
            if entry.reads > 1 && id.name.len() > key_len + 2 {
                return None;
            }
            // Several keys can point at the same function. Check it only once.
            if let Some(function) = function.take() {
                // Check every destination before rewriting any call. An inner
                // binding with the same name would capture the new identifier.
                if scoping
                    .get_resolved_references(symbol)
                    .any(|read| scoping.find_binding(read.scope_id(), id.name) != Some(target))
                {
                    return None;
                }
                let mut receiver = ReceiverUse(false);
                receiver.visit_formal_parameters(&function.params);
                receiver.visit_function_body(function.body.as_ref()?);
                if receiver.0 {
                    return None;
                }
            }
            entry.state = PropertyState::Function(id.name, target);
        }
        self.properties
            .values()
            .all(|p| matches!(p.state, PropertyState::Function(..)))
            .then_some(())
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
            PropertyState::Unresolved | PropertyState::Retained | PropertyState::Function(..) => {
                None
            }
        }
    }

    fn prune_properties(&self, object: &mut ObjectExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        object.properties.retain(|property| {
            let name = property.key().and_then(PropertyKey::literal_name).unwrap();
            if self.properties.get(&name).is_some_and(|entry| {
                matches!(entry.state, PropertyState::Retained | PropertyState::Function(..))
            }) {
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
        let member = match &*expr {
            Expression::ChainExpression(chain) => chain.expression.as_member_expression(),
            _ => expr.as_member_expression(),
        };
        let Some(member) = member else { return };
        let Expression::Identifier(ident) = member.object() else { return };
        let direct_call = !member.optional()
            && !matches!(expr, Expression::ChainExpression(_))
            && matches!(ctx.parent(), Ancestor::CallExpressionCallee(call) if !call.optional());
        let Some(object) = ObjectReads::for_reference(ident, ctx) else { return };
        let Some(name) = Self::object_member_key(member) else { return };
        match object.state {
            ReadState::Finished | ReadState::DispatchReady => {}
            ReadState::Collecting { ref mut all_direct_calls, .. } => {
                *all_direct_calls &= direct_call;
                object.record_reference([name]);
            }
            ReadState::DispatchActive => {
                if direct_call
                    && let Some(Property { state: PropertyState::Function(name, target), .. }) =
                        object.properties.get(&name)
                {
                    let (name, target) = (*name, *target);
                    if ctx.scoping().find_binding(ctx.current_scope_id(), name) == Some(target) {
                        let replacement = ctx.new_read_identifier(expr.span(), name, Some(target));
                        ctx.replace_expression(expr, replacement);
                    }
                }
            }
            ReadState::Ready { .. } => {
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
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol_id = ident.symbol_id();
        let Some(reads) = ctx.state.symbols.object_reads.get(&symbol_id) else {
            ObjectReads::register(ident, object, ctx);
            return;
        };
        if matches!(reads.state, ReadState::DispatchReady) {
            let safe = !ctx.state.symbols.seen_references.has_bit(symbol_id.index())
                && !ctx.state.symbols.references(symbol_id).has_writes()
                && ctx.scoping().get_resolved_reference_ids(symbol_id).len() == reads.references
                && object.properties.len() == reads.properties.len()
                && object.properties.iter().all(|prop| {
                    let Some(prop) = prop.as_property() else { return false };
                    let Expression::Identifier(id) = &prop.value else { return false };
                    let Some(key) = prop.key.literal_name() else { return false };
                    matches!(reads.properties.get(&key).map(|entry| &entry.state),
                        Some(PropertyState::Function(name, target))
                            if *name == id.name
                            && ctx.scoping().get_reference(id.reference_id()).symbol_id() == Some(*target)
                            && !ctx.state.symbols.references(*target).has_writes()
                            && !ctx.state.symbols.function_is_dead(*target))
                });
            let reads = ctx.state.symbols.object_reads.get_mut(&symbol_id).unwrap();
            reads.state = if safe { ReadState::DispatchActive } else { ReadState::Finished };
            return;
        }
        if matches!(reads.state, ReadState::Finished | ReadState::Collecting { literal: true, .. })
        {
            return;
        }
        let literal = object.is_literal_value(true, ctx);
        if !literal || !matches!(reads.state, ReadState::Ready { .. }) {
            let reads = ctx.state.symbols.object_reads.get_mut(&symbol_id).unwrap();
            reads.reset(ReadState::Collecting { literal, all_direct_calls: true });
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

        let retain_object = reads.plan_rewrites();
        if retain_object {
            reads.prune_properties(object, ctx);
        }
        ctx.state.symbols.object_reads.insert(symbol_id, reads);
    }
}
