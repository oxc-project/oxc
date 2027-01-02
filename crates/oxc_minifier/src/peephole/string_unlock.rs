use rustc_hash::{FxHashMap, FxHashSet};

use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::constant_evaluation::ConstantValue;
use oxc_semantic::Scoping;
use oxc_syntax::{
    identifier::is_identifier_name_patched, reference::ReferenceId, symbol::SymbolId,
};

use super::PeepholeOptimizations;
use crate::{CompressOptionsUnused, TraverseCtx, literal_size, symbol_value::SymbolValue};

impl<'a> PeepholeOptimizations {
    pub fn publish_string_unlock_reads(program: &Program<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        if ctx.is_tree_shake_only()
            || ctx.options().unused == CompressOptionsUnused::Keep
            || ctx.scoping().root_scope_flags().contains_direct_eval()
        {
            return false;
        }

        let scoping = ctx.scoping();
        let symbols = &ctx.state.symbols;
        let candidates = scoping
            .symbol_ids()
            .filter_map(|id| {
                if !scoping.symbol_flags(id).is_const_variable()
                    || symbols.is_implicitly_observable(id)
                {
                    return None;
                }
                let references = symbols.references(id);
                let binding = symbols.value(id)?;
                let constant @ ConstantValue::String(value) = binding.initialized_constant()?
                else {
                    return None;
                };
                if !references.has_multiple_reads()
                    || !binding.can_inline_constant_binding(references)
                    || SymbolValue::can_inline_constant(constant, references, None)
                {
                    return None;
                }
                let value = value.as_str()?;
                Some((
                    id,
                    Candidate {
                        value,
                        quoted_len: literal_size::constant_upper_bound(constant)?,
                        identifier_name: is_identifier_name_patched(value),
                        remaining: None,
                        read_count: references.read_count(),
                        reads: Vec::new(),
                    },
                ))
            })
            .collect::<FxHashMap<_, _>>();
        if candidates.is_empty() {
            ctx.state.symbols.string_unlock_reads.clear();
            return false;
        }

        let mut visitor = UnlockingReads { scoping, candidates };
        visitor.visit_program(program);
        let reads = visitor
            .candidates
            .into_values()
            .filter(|candidate| candidate.reads.len() == candidate.read_count)
            .flat_map(|candidate| candidate.reads)
            .collect::<FxHashSet<_>>();
        let published = &mut ctx.state.symbols.string_unlock_reads;
        let revisit = !reads.is_empty() && *published != reads;
        *published = reads;
        revisit
    }
}

struct Candidate<'s> {
    value: &'s str,
    quoted_len: usize,
    identifier_name: bool,
    remaining: Option<usize>,
    read_count: usize,
    reads: Vec<ReferenceId>,
}

#[derive(Clone, Copy)]
enum Site {
    Member,
    ObjectProperty,
    ObjectMethod,
    Class { is_static: bool, is_method: bool },
    Typeof,
}

struct UnlockingReads<'s> {
    scoping: &'s Scoping,
    candidates: FxHashMap<SymbolId, Candidate<'s>>,
}

impl UnlockingReads<'_> {
    fn record(&mut self, ident: &IdentifierReference<'_>, site: Site) {
        let id = ident.reference_id();
        let reference = self.scoping.get_reference(id);
        let Some(symbol_id) = reference.symbol_id() else { return };
        let Some(candidate) = self.candidates.get_mut(&symbol_id) else { return };
        let Some(remaining) = candidate.remaining else { return };
        if !reference.flags().is_read() {
            return;
        }
        let added = match site {
            Site::Member if candidate.identifier_name => candidate.value.len().saturating_sub(2),
            Site::Member => return,
            Site::ObjectProperty if candidate.value == "__proto__" => return,
            Site::Class { is_static, is_method }
                if PeepholeOptimizations::class_key_must_stay_computed(
                    candidate.value,
                    is_static,
                    is_method,
                ) =>
            {
                return;
            }
            Site::Typeof => candidate.quoted_len - 1,
            _ => {
                let key_len = if candidate.identifier_name {
                    candidate.value.len()
                } else {
                    candidate.quoted_len
                };
                key_len.saturating_sub(3)
            }
        };
        candidate.remaining = remaining.checked_sub(added);
        if candidate.remaining.is_some() {
            candidate.reads.push(id);
        }
    }
}

impl<'a> VisitJs<'a> for UnlockingReads<'_> {
    fn leave_node(&mut self, kind: AstKind<'a>) {
        let (key, site) = match kind {
            AstKind::VariableDeclarator(decl) => {
                if let BindingPattern::BindingIdentifier(ident) = &decl.id
                    && let Some(candidate) = self.candidates.get_mut(&ident.symbol_id())
                    && let Some(Expression::StringLiteral(init)) = &decl.init
                    && init.value.as_str() == Some(candidate.value)
                {
                    // The string, quotes, and at least `k=,` disappear. Allow
                    // the same eight extra bytes as multi-read number inlining.
                    candidate.remaining = Some(candidate.value.len() + 2 + 3 + 8);
                }
                return;
            }
            AstKind::ComputedMemberExpression(member) => {
                if let Expression::Identifier(ident) = &member.expression {
                    self.record(ident, Site::Member);
                }
                return;
            }
            AstKind::BinaryExpression(binary) if binary.operator.is_equality() => {
                match (&binary.left, &binary.right) {
                    (Expression::Identifier(ident), Expression::UnaryExpression(unary))
                    | (Expression::UnaryExpression(unary), Expression::Identifier(ident))
                        if unary.operator.is_typeof() =>
                    {
                        self.record(ident, Site::Typeof);
                    }
                    _ => {}
                }
                return;
            }
            AstKind::ObjectProperty(prop) => (&prop.key, Site::ObjectProperty),
            AstKind::ObjectMethodProperty(prop) => (&prop.key, Site::ObjectMethod),
            AstKind::MethodDefinition(prop) => {
                (&prop.key, Site::Class { is_static: prop.r#static, is_method: true })
            }
            AstKind::PropertyDefinition(prop) => {
                (&prop.key, Site::Class { is_static: prop.r#static, is_method: false })
            }
            AstKind::AccessorProperty(prop) => {
                (&prop.key, Site::Class { is_static: prop.r#static, is_method: false })
            }
            _ => return,
        };
        if let PropertyKey::Identifier(ident) = key {
            self.record(ident, site);
        }
    }
}
