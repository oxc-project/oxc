// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! RenameVariables — renames variables for output, assigns unique names,
//! handles SSA renames.
//!
//! Corresponds to `src/ReactiveScopes/RenameVariables.ts`.

use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use oxc_str::{Ident, IdentHashMap, IdentHashSet};

use crate::react_compiler_hir::DeclarationId;
use crate::react_compiler_hir::EvaluationOrder;
use crate::react_compiler_hir::FunctionId;
use crate::react_compiler_hir::IdentifierId;
use crate::react_compiler_hir::IdentifierName;
use crate::react_compiler_hir::InstructionValue;
use crate::react_compiler_hir::ParamPattern;
use crate::react_compiler_hir::Place;
use crate::react_compiler_hir::PrunedReactiveScopeBlock;
use crate::react_compiler_hir::ReactiveBlock;
use crate::react_compiler_hir::ReactiveFunction;
use crate::react_compiler_hir::ReactiveScopeBlock;
use crate::react_compiler_hir::ReactiveStatement;
use crate::react_compiler_hir::ReactiveTerminal;
use crate::react_compiler_hir::ReactiveTerminalStatement;
use crate::react_compiler_hir::ReactiveValue;
use crate::react_compiler_hir::environment::Environment;

use crate::react_compiler_reactive_scopes::visitors;
use crate::react_compiler_reactive_scopes::visitors::ReactiveFunctionVisitor;

// =============================================================================
// Scopes
// =============================================================================

#[inline]
fn format_prefixed_u32(buf: &mut [u8; 16], prefix: u8, mut n: u32) -> &str {
    let mut pos = buf.len();
    if n == 0 {
        pos -= 1;
        buf[pos] = b'0';
    } else {
        while n > 0 {
            pos -= 1;
            buf[pos] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    pos -= 1;
    buf[pos] = prefix;
    std::str::from_utf8(&buf[pos..]).unwrap()
}

#[inline]
fn format_suffixed_u32<'b>(buf: &'b mut [u8; 64], base: &str, mut n: u32) -> Option<&'b str> {
    let mut digits = [0u8; 10];
    let mut dpos = digits.len();
    if n == 0 {
        dpos -= 1;
        digits[dpos] = b'0';
    } else {
        while n > 0 {
            dpos -= 1;
            digits[dpos] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    let digit_slice = &digits[dpos..];
    let total_len = base.len() + 1 + digit_slice.len();
    if total_len > buf.len() {
        return None;
    }
    buf[..base.len()].copy_from_slice(base.as_bytes());
    buf[base.len()] = b'$';
    buf[base.len() + 1..total_len].copy_from_slice(digit_slice);
    std::str::from_utf8(&buf[..total_len]).ok()
}

#[derive(Clone, Copy, Default)]
struct ScopeFrame {
    entries_start: usize,
    suffix_undo_start: usize,
    next_t: u32,
    next_jsx: u32,
}

struct Scopes<'a> {
    seen: FxHashMap<DeclarationId, IdentifierName<'a>>,
    active_names: IdentHashSet<'a>,
    scope_entries: Vec<Ident<'a>>,
    scope_frames: SmallVec<[ScopeFrame; 8]>,
    suffix_counters: IdentHashMap<'a, u32>,
    suffix_undo: Vec<(Ident<'a>, Option<u32>)>,
    globals: IdentHashSet<'a>,
    names: IdentHashSet<'a>,
}

impl<'a> Scopes<'a> {
    fn new(globals: IdentHashSet<'a>) -> Self {
        let mut scope_frames = SmallVec::new();
        scope_frames.push(ScopeFrame::default());
        Self {
            seen: FxHashMap::default(),
            active_names: IdentHashSet::default(),
            scope_entries: Vec::new(),
            scope_frames,
            suffix_counters: IdentHashMap::default(),
            suffix_undo: Vec::new(),
            globals,
            names: IdentHashSet::default(),
        }
    }

    #[inline]
    fn is_taken(&self, name: &str) -> bool {
        self.active_names.contains(name) || self.globals.contains(name)
    }

    fn visit_identifier(&mut self, identifier_id: IdentifierId, env: &Environment<'a>) {
        let identifier = &env.identifiers[identifier_id];
        let Some(original_name) = identifier.name else {
            return;
        };
        let declaration_id = identifier.declaration_id;

        if self.seen.contains_key(&declaration_id) {
            return;
        }

        let original_ident = match original_name {
            IdentifierName::Named(v) | IdentifierName::Promoted(v) => v,
        };
        let original_value = original_ident.as_str();
        let is_promoted = matches!(original_name, IdentifierName::Promoted(_));
        let is_promoted_temp = is_promoted && original_value.starts_with("#t");
        let is_promoted_jsx = is_promoted && original_value.starts_with("#T");

        let name: Ident<'a> = if is_promoted_temp {
            let mut id = self.scope_frames.last().unwrap().next_t;
            let mut buf = [0u8; 16];
            loop {
                let cand = format_prefixed_u32(&mut buf, b't', id);
                id += 1;
                if !self.is_taken(cand) {
                    self.scope_frames.last_mut().unwrap().next_t = id;
                    break Ident::from_str_in(cand, &env.allocator);
                }
            }
        } else if is_promoted_jsx {
            let mut id = self.scope_frames.last().unwrap().next_jsx;
            let mut buf = [0u8; 16];
            loop {
                let cand = format_prefixed_u32(&mut buf, b'T', id);
                id += 1;
                if !self.is_taken(cand) {
                    self.scope_frames.last_mut().unwrap().next_jsx = id;
                    break Ident::from_str_in(cand, &env.allocator);
                }
            }
        } else if !self.is_taken(original_value) {
            original_ident
        } else {
            let prev = self.suffix_counters.get(original_value).copied();
            let mut id = prev.unwrap_or(0);
            let mut buf = [0u8; 64];
            let chosen = loop {
                if let Some(cand) = format_suffixed_u32(&mut buf, original_value, id) {
                    id += 1;
                    if !self.is_taken(cand) {
                        break Ident::from_str_in(cand, &env.allocator);
                    }
                } else {
                    let cand = format!("{original_value}${id}");
                    id += 1;
                    if !self.is_taken(&cand) {
                        break Ident::from_str_in(&cand, &env.allocator);
                    }
                }
            };
            self.suffix_undo.push((original_ident, prev));
            self.suffix_counters.insert(original_ident, id);
            chosen
        };

        let identifier_name = IdentifierName::Named(name);
        self.seen.insert(declaration_id, identifier_name);
        self.active_names.insert(name);
        self.scope_entries.push(name);
        self.names.insert(name);
    }

    fn enter(&mut self) {
        let top = *self.scope_frames.last().unwrap();
        self.scope_frames.push(ScopeFrame {
            entries_start: self.scope_entries.len(),
            suffix_undo_start: self.suffix_undo.len(),
            next_t: top.next_t,
            next_jsx: top.next_jsx,
        });
    }

    fn leave(&mut self) {
        let frame = self.scope_frames.pop().unwrap();
        for name in self.scope_entries.drain(frame.entries_start..) {
            self.active_names.remove(&name);
        }
        for (key, prev) in self.suffix_undo.drain(frame.suffix_undo_start..).rev() {
            match prev {
                Some(v) => {
                    self.suffix_counters.insert(key, v);
                }
                None => {
                    self.suffix_counters.remove(&key);
                }
            }
        }
    }
}

// =============================================================================
// Visitor — TS: `class Visitor extends ReactiveFunctionVisitor<Scopes>`
// =============================================================================

struct Visitor<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a, 'e> ReactiveFunctionVisitor<'a> for Visitor<'a, 'e> {
    type State = Scopes<'a>;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    /// TS: `visitParam(place, state) { state.visit(place.identifier) }`
    fn visit_param(&self, place: &Place, state: &mut Scopes<'a>) {
        state.visit_identifier(place.identifier, self.env);
    }

    /// TS: `visitLValue(_id, lvalue, state) { state.visit(lvalue.identifier) }`
    fn visit_lvalue(&self, _id: EvaluationOrder, lvalue: &Place, state: &mut Scopes<'a>) {
        state.visit_identifier(lvalue.identifier, self.env);
    }

    /// TS: `visitPlace(_id, place, state) { state.visit(place.identifier) }`
    fn visit_place(&self, _id: EvaluationOrder, place: &Place, state: &mut Scopes<'a>) {
        state.visit_identifier(place.identifier, self.env);
    }

    /// TS: `visitBlock(block, state) { state.enter(() => { this.traverseBlock(block, state) }) }`
    fn visit_block(&self, block: &ReactiveBlock<'a>, state: &mut Scopes<'a>) {
        state.enter();
        self.traverse_block(block, state);
        state.leave();
    }

    /// TS: `visitPrunedScope(scopeBlock, state) { this.traverseBlock(scopeBlock.instructions, state) }`
    /// No enter/leave — names assigned inside pruned scopes remain visible in
    /// the enclosing scope, preventing name reuse.
    fn visit_pruned_scope(&self, scope: &PrunedReactiveScopeBlock<'a>, state: &mut Scopes<'a>) {
        self.traverse_block(&scope.instructions, state);
    }

    /// TS: `visitScope(scope, state) { for (const [_, decl] of scope.scope.declarations) state.visit(decl.identifier); this.traverseScope(scope, state) }`
    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Scopes<'a>) {
        let scope_data = &self.env.scopes[scope.scope];
        for (_, decl) in &scope_data.declarations {
            state.visit_identifier(decl.identifier, self.env);
        }
        self.traverse_scope(scope, state);
    }

    /// TS: `visitValue(id, value, state) { this.traverseValue(id, value, state); if (value.kind === 'FunctionExpression' || value.kind === 'ObjectMethod') this.visitHirFunction(value.loweredFunc.func, state) }`
    fn visit_value(&self, id: EvaluationOrder, value: &ReactiveValue<'a>, state: &mut Scopes<'a>) {
        self.traverse_value(id, value, state);
        if let ReactiveValue::Instruction(
            InstructionValue::FunctionExpression { lowered_func, .. }
            | InstructionValue::ObjectMethod { lowered_func, .. },
        ) = value
        {
            self.visit_hir_function(lowered_func.func, state);
        }
    }
}

// =============================================================================
// Public entry point
// =============================================================================

/// Renames variables for output — assigns unique names, handles SSA renames.
/// Returns a Set of all unique variable names used.
/// TS: `renameVariables`
pub fn rename_variables<'a>(
    func: &mut ReactiveFunction<'a>,
    env: &mut Environment<'a>,
) -> IdentHashSet<'a> {
    let globals = collect_referenced_globals(&func.body, env);

    // Phase 1: Use ReactiveFunctionVisitor to compute the rename mapping.
    // This collects DeclarationId -> IdentifierName without mutating env.
    let mut scopes = Scopes::new(globals);
    rename_variables_impl(func, &Visitor { env }, &mut scopes);

    // Phase 2: Apply the computed renames to all identifiers in env.
    if !scopes.seen.is_empty() {
        for identifier in env.identifiers.iter_mut() {
            if let Some(mapped_name) = scopes.seen.get(&identifier.declaration_id)
                && let Some(prev_name) = identifier.name
            {
                if matches!(prev_name, IdentifierName::Promoted(_)) {
                    env.promoted_declarations.insert(identifier.declaration_id);
                }
                identifier.name = Some(*mapped_name);
            }
        }
    }

    let mut result: IdentHashSet<'a> = scopes.names;
    result.extend(scopes.globals);
    result
}

/// TS: `renameVariablesImpl`
fn rename_variables_impl<'a>(
    func: &ReactiveFunction<'a>,
    visitor: &Visitor<'a, '_>,
    scopes: &mut Scopes<'a>,
) {
    scopes.enter();
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        visitor.visit_param(place, scopes);
    }
    visitors::visit_reactive_function(func, visitor, scopes);
    scopes.leave();
}

// =============================================================================
// CollectReferencedGlobals
// =============================================================================

/// Collects all globally referenced names from the reactive function.
/// TS: `collectReferencedGlobals`
fn collect_referenced_globals<'a>(
    block: &ReactiveBlock<'a>,
    env: &Environment<'a>,
) -> IdentHashSet<'a> {
    let mut globals = IdentHashSet::default();
    collect_globals_block(block, &mut globals, env);
    globals
}

fn collect_globals_block<'a>(
    block: &ReactiveBlock<'a>,
    globals: &mut IdentHashSet<'a>,
    env: &Environment<'a>,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                collect_globals_value(&instr.value, globals, env);
            }
            ReactiveStatement::Scope(scope) => {
                collect_globals_block(&scope.instructions, globals, env);
            }
            ReactiveStatement::PrunedScope(scope) => {
                collect_globals_block(&scope.instructions, globals, env);
            }
            ReactiveStatement::Terminal(terminal) => {
                collect_globals_terminal(terminal, globals, env);
            }
        }
    }
}

fn collect_globals_value<'a>(
    value: &ReactiveValue<'a>,
    globals: &mut IdentHashSet<'a>,
    env: &Environment<'a>,
) {
    match value {
        ReactiveValue::Instruction(iv) => {
            if let InstructionValue::LoadGlobal { binding, .. } = iv {
                globals.insert(binding.name());
            }
            // Visit inner functions
            match iv {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    collect_globals_hir_function(lowered_func.func, globals, env);
                }
                _ => {}
            }
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for instr in instructions {
                collect_globals_value(&instr.value, globals, env);
            }
            collect_globals_value(inner, globals, env);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            collect_globals_value(test, globals, env);
            collect_globals_value(consequent, globals, env);
            collect_globals_value(alternate, globals, env);
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            collect_globals_value(left, globals, env);
            collect_globals_value(right, globals, env);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            collect_globals_value(inner, globals, env);
        }
    }
}

/// Recursively collects LoadGlobal names from an inner HIR function.
fn collect_globals_hir_function<'a>(
    func_id: FunctionId,
    globals: &mut IdentHashSet<'a>,
    env: &Environment<'a>,
) {
    let inner_func = &env.functions[func_id];
    for block in inner_func.body.blocks.values() {
        for &instr_id in &block.instructions {
            let instr = &inner_func.instructions[instr_id.index()];
            if let InstructionValue::LoadGlobal { binding, .. } = &instr.value {
                globals.insert(binding.name());
            }
            // Recurse into nested function expressions
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    collect_globals_hir_function(lowered_func.func, globals, env);
                }
                _ => {}
            }
        }
    }
}

fn collect_globals_terminal<'a>(
    stmt: &ReactiveTerminalStatement<'a>,
    globals: &mut IdentHashSet<'a>,
    env: &Environment<'a>,
) {
    match &stmt.terminal {
        ReactiveTerminal::Break { .. } | ReactiveTerminal::Continue { .. } => {}
        ReactiveTerminal::Return { .. } | ReactiveTerminal::Throw { .. } => {}
        ReactiveTerminal::For { init, test, update, loop_block, .. } => {
            collect_globals_value(init, globals, env);
            collect_globals_value(test, globals, env);
            collect_globals_block(loop_block, globals, env);
            if let Some(update) = update {
                collect_globals_value(update, globals, env);
            }
        }
        ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
            collect_globals_value(init, globals, env);
            collect_globals_value(test, globals, env);
            collect_globals_block(loop_block, globals, env);
        }
        ReactiveTerminal::ForIn { init, loop_block, .. } => {
            collect_globals_value(init, globals, env);
            collect_globals_block(loop_block, globals, env);
        }
        ReactiveTerminal::DoWhile { loop_block, test, .. } => {
            collect_globals_block(loop_block, globals, env);
            collect_globals_value(test, globals, env);
        }
        ReactiveTerminal::While { test, loop_block, .. } => {
            collect_globals_value(test, globals, env);
            collect_globals_block(loop_block, globals, env);
        }
        ReactiveTerminal::If { consequent, alternate, .. } => {
            collect_globals_block(consequent, globals, env);
            if let Some(alt) = alternate {
                collect_globals_block(alt, globals, env);
            }
        }
        ReactiveTerminal::Switch { cases, .. } => {
            for case in cases {
                if let Some(block) = &case.block {
                    collect_globals_block(block, globals, env);
                }
            }
        }
        ReactiveTerminal::Label { block, .. } => {
            collect_globals_block(block, globals, env);
        }
        ReactiveTerminal::Try { block, handler, .. } => {
            collect_globals_block(block, globals, env);
            collect_globals_block(handler, globals, env);
        }
    }
}
