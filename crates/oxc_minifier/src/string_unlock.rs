//! Use-site-aware inlining of multi-read string constants.
//!
//! `SymbolValue::can_inline_constant` gates multi-read constants by printed
//! size, which keeps longer strings as bindings. That also blocks the folds
//! that need a literal at the use site: `obj[K]` cannot become `obj.K`,
//! `{ [K]: v }` cannot become `{ K: v }`, and `typeof x === K` cannot fold or
//! use V8's `TestTypeOf`. At these "unlocking" sites the literal form unlocks
//! a structural fold, so inlining every read can be a size win despite the
//! duplication, and it always removes a dynamic keyed access.
//!
//! The decision needs every read of a binding to sit at an unlocking site,
//! but a traversal sees one read at a time. Each peephole pass therefore ends
//! with this analysis: when every live read of a string constant sits at an
//! unlocking site and the estimated size change stays within budget, the reads
//! are published to [`crate::symbol_state::SymbolState::string_unlock_reads`],
//! and the next pass inlines them at those sites.

use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_ecmascript::constant_evaluation::ConstantValue;
use oxc_semantic::Scoping;
use oxc_syntax::{
    identifier::is_identifier_name_patched, reference::ReferenceId, symbol::SymbolId,
};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    TraverseCtx, literal_size,
    symbol_value::{InitializedValue, ValueOrigin},
};

/// Extra bytes a published binding may cost beyond the declaration it
/// removes. Mirrors the eight bytes `SymbolValue::can_inline_number` grants
/// numbers with multiple reads.
const GROWTH_BUDGET: usize = 8;

/// What a computed key site may print once its constant is inlined.
#[derive(Clone, Copy)]
enum KeySite {
    /// Data property of an object literal.
    ObjectProperty,
    /// Method or accessor of an object literal.
    ObjectMethod,
    /// Class element, with its `static` flag and whether it is a method.
    ClassElement { is_static: bool, is_method: bool },
}

/// Estimated size change of inlining one binding's reads, assuming a
/// one-byte mangled name.
struct UnlockStats<'a> {
    /// The constant's string content.
    value: &'a str,
    /// The constant's printed length, including quotes and escapes.
    printed: usize,
    /// Whether the binding's declarator has been seen yet. A read that
    /// precedes the declarator in traversal order is exited before
    /// `init_symbol_value` runs, so its value is unavailable when the read
    /// is visited again, and inlining it would loop forever.
    declared: bool,
    /// A read was seen before the declarator.
    poisoned: bool,
    /// Reads seen at unlocking sites after the declarator.
    unlocking_reads: u32,
    /// Estimated growth of inlining those reads, before the removed
    /// declaration is credited.
    growth: usize,
    /// The unlocking reads.
    references: Vec<ReferenceId>,
}

/// Publish reads of multi-read string constants that can be inlined at
/// unlocking sites. Returns whether anything was published, which needs
/// another pass to consume.
pub fn publish(program: &Program<'_>, ctx: &mut TraverseCtx<'_>) -> bool {
    if ctx.state.is_tree_shake_only() {
        ctx.state.symbols.clear_string_unlock_reads();
        return false;
    }

    // A candidate is a binding whose declaration can be removed and whose
    // value is a string constant with multiple reads.
    let mut candidates = FxHashMap::<SymbolId, UnlockStats<'_>>::default();
    let symbols = &ctx.state.symbols;
    let scoping = ctx.scoping();
    for symbol_id in scoping.symbol_ids() {
        let references = symbols.references(symbol_id);
        if !references.has_multiple_reads() || references.has_writes() {
            continue;
        }
        let Some(value) = symbols.value(symbol_id) else { continue };
        if value.written
            || value.implicit_undefined
            || matches!(value.origin, ValueOrigin::IifeArgument)
            || symbols.is_implicitly_observable(symbol_id)
        {
            continue;
        }
        let Some(InitializedValue::Constant(ConstantValue::String(string))) =
            value.initialized_value
        else {
            continue;
        };
        // A lone surrogate prints as an escape sequence longer than its bytes.
        let Some(value) = string.as_str() else { continue };
        let Some(printed) = literal_size::constant_upper_bound(&ConstantValue::String(string))
        else {
            continue;
        };
        candidates.insert(
            symbol_id,
            UnlockStats {
                value,
                printed,
                declared: false,
                poisoned: false,
                unlocking_reads: 0,
                growth: 0,
                references: Vec::new(),
            },
        );
    }

    let mut published = FxHashSet::default();
    if !candidates.is_empty() {
        let mut analyzer = StringUnlockAnalyzer { scoping, candidates: &mut candidates };
        analyzer.visit_program(program);

        for (symbol_id, stats) in &candidates {
            let reads = ctx.state.symbols.usage(*symbol_id).read_count();
            // Every live read must be at an unlocking site, so inlining them
            // all removes the declaration: `x = "…"` plus its separator, with
            // a one-byte mangled name.
            let savings = stats.printed + 3;
            if !stats.poisoned
                && stats.unlocking_reads == reads
                && stats.growth <= savings + GROWTH_BUDGET
            {
                published.extend(stats.references.iter().copied());
            }
        }
    }

    let published_any = !published.is_empty();
    ctx.state.symbols.replace_string_unlock_reads(published);
    published_any
}

/// Classify every read of a candidate binding by its position in the AST.
struct StringUnlockAnalyzer<'s, 'c, 'a> {
    scoping: &'s Scoping,
    candidates: &'c mut FxHashMap<SymbolId, UnlockStats<'a>>,
}

impl<'a> VisitJs<'a> for StringUnlockAnalyzer<'_, '_, 'a> {
    fn visit_computed_member_expression(&mut self, it: &ComputedMemberExpression<'a>) {
        self.member_key(&it.expression);
        walk_js::walk_computed_member_expression(self, it);
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        self.property_key(&it.key, KeySite::ObjectProperty);
        walk_js::walk_object_property(self, it);
    }

    fn visit_object_method_property(&mut self, it: &ObjectMethodProperty<'a>) {
        self.property_key(&it.key, KeySite::ObjectMethod);
        walk_js::walk_object_method_property(self, it);
    }

    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        self.property_key(
            &it.key,
            KeySite::ClassElement { is_static: it.r#static, is_method: false },
        );
        walk_js::walk_property_definition(self, it);
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        self.property_key(
            &it.key,
            KeySite::ClassElement { is_static: it.r#static, is_method: true },
        );
        walk_js::walk_method_definition(self, it);
    }

    fn visit_accessor_property(&mut self, it: &AccessorProperty<'a>) {
        self.property_key(
            &it.key,
            KeySite::ClassElement { is_static: it.r#static, is_method: false },
        );
        walk_js::walk_accessor_property(self, it);
    }

    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        if it.operator.is_equality() {
            let is_typeof = |expr: &Expression<'a>| matches!(expr, Expression::UnaryExpression(unary) if unary.operator.is_typeof());
            if is_typeof(&it.left) {
                self.typeof_operand(&it.right);
            }
            if is_typeof(&it.right) {
                self.typeof_operand(&it.left);
            }
        }
        walk_js::walk_binary_expression(self, it);
    }

    /// Mark candidates this declarator binds after its subtree: a read inside
    /// the subtree is exited before `init_symbol_value` runs, so it must not
    /// be published.
    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        walk_js::walk_variable_declarator(self, it);
        if let BindingPattern::BindingIdentifier(id) = &it.id
            && let Some(stats) = self.candidates.get_mut(&id.symbol_id())
        {
            stats.declared = true;
        }
    }
}

impl<'a> StringUnlockAnalyzer<'_, '_, 'a> {
    /// `obj[K]`: a valid `IdentifierName` unlocks `obj.K`.
    fn member_key(&mut self, expr: &Expression<'a>) {
        let Expression::Identifier(ident) = expr else { return };
        let Some(stats) = self.unlocking_read(ident) else { return };
        if !is_identifier_name_patched(stats.value) {
            return;
        }
        // `.name` replaces `[x]`.
        stats.growth += stats.value.len().saturating_sub(2);
        Self::record(stats, ident);
    }

    /// `{ [K]: v }`: any string unlocks a static key, except where the
    /// static form changes meaning or is an early error.
    fn property_key(&mut self, key: &PropertyKey<'a>, site: KeySite) {
        // Non-computed keys are `StaticIdentifier` and friends, so an
        // identifier read here is necessarily computed.
        let PropertyKey::Identifier(ident) = key else { return };
        let Some(stats) = self.unlocking_read(ident) else { return };
        let value = stats.value;
        let keep_computed = match site {
            // `__proto__` as a data-property key sets the prototype, while
            // the computed form does not.
            KeySite::ObjectProperty => value == "__proto__",
            KeySite::ObjectMethod => false,
            KeySite::ClassElement { is_static, is_method } => {
                matches!(value, "prototype" if is_static)
                    || matches!(value, "constructor" if !is_method || !is_static)
                    || value == "#constructor"
            }
        };
        if keep_computed {
            return;
        }
        // An identifier-name key prints bare, any other string quoted. Both
        // replace `[x]`.
        stats.growth += if is_identifier_name_patched(value) {
            stats.value.len().saturating_sub(3)
        } else {
            stats.printed.saturating_sub(3)
        };
        Self::record(stats, ident);
    }

    /// `typeof x === K`: the literal unlocks the `typeof` folds, at the cost
    /// of printing the literal in place of the name.
    fn typeof_operand(&mut self, expr: &Expression<'a>) {
        let Expression::Identifier(ident) = expr else { return };
        let Some(stats) = self.unlocking_read(ident) else { return };
        // A quoted literal replaces the one-byte name; comparisons against
        // strings no `typeof` can produce fold to a boolean constant.
        stats.growth += stats.printed.saturating_sub(1);
        Self::record(stats, ident);
    }

    /// The stats of a read whose site can unlock a fold, or `None` when the
    /// binding is not a candidate or the read precedes its declaration.
    fn unlocking_read(&mut self, ident: &IdentifierReference<'a>) -> Option<&mut UnlockStats<'a>> {
        let symbol_id = self.scoping.get_reference(ident.reference_id()).symbol_id()?;
        let stats = self.candidates.get_mut(&symbol_id)?;
        if !stats.declared {
            stats.poisoned = true;
            return None;
        }
        Some(stats)
    }

    fn record(stats: &mut UnlockStats<'a>, ident: &IdentifierReference<'a>) {
        stats.unlocking_reads += 1;
        stats.references.push(ident.reference_id());
    }
}
