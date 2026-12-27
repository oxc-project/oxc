// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Validates against components that are created dynamically and whose identity
//! is not guaranteed to be stable (which would cause the component to reset on
//! each re-render).
//!
//! Port of ValidateStaticComponents.ts.

use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use oxc_diagnostics::Diagnostics;
use oxc_index::IndexSlice;
use oxc_span::Span;

use crate::{
    diagnostics,
    react_compiler_hir::{
        FunctionId, HirFunction, IdentifierId, Instruction, InstructionValue, JsxTag, Phi, Terminal,
    },
};

enum Step<'hir, 'a> {
    Phi(&'hir Phi<'a>),
    Instruction(&'hir Instruction<'a>),
    Return(IdentifierId),
}

fn steps<'hir, 'a>(func: &'hir HirFunction<'a>) -> impl Iterator<Item = Step<'hir, 'a>> {
    func.body.blocks.values().flat_map(|block| {
        let phis = block.phis.iter().map(Step::Phi);
        let instructions =
            block.instructions.iter().map(|id| Step::Instruction(&func.instructions[id.index()]));
        let ret = match &block.terminal {
            Terminal::Return { value, .. } => Some(Step::Return(value.identifier)),
            _ => None,
        };
        phis.chain(instructions).chain(ret)
    })
}

/// Validates that components used in JSX are not dynamically created during render.
/// Returns the diagnostics found (may be empty).
/// Called via `env.logErrors()` pattern in Pipeline.ts.
pub fn validate_static_components<'a>(
    func: &HirFunction<'a>,
    functions: &IndexSlice<FunctionId, [HirFunction<'a>]>,
) -> Diagnostics {
    let mut error = Diagnostics::new();
    let mut known_dynamic_components: FxHashMap<IdentifierId, Option<Span>> = FxHashMap::default();
    let mut memo_callbacks = FxHashMap::default();
    let mut worklist: SmallVec<[_; 1]> = smallvec::smallvec![(steps(func), None)];

    while let Some((steps_iter, call_result)) = worklist.last_mut() {
        let Some(step) = steps_iter.next() else {
            worklist.pop();
            continue;
        };
        let instr = match step {
            Step::Phi(phi) => {
                for operand in phi.operands.values() {
                    if let Some(span) = known_dynamic_components.get(&operand.identifier) {
                        known_dynamic_components.insert(phi.place.identifier, *span);
                        break;
                    }
                }
                continue;
            }
            Step::Return(returned) => {
                if let Some(result) = *call_result
                    && let Some(span) = known_dynamic_components.get(&returned).copied()
                {
                    known_dynamic_components.entry(result).or_insert(span);
                }
                continue;
            }
            Step::Instruction(instr) => instr,
        };
        let lvalue_id = instr.lvalue.identifier;

        match &instr.value {
            InstructionValue::FunctionExpression { lowered_func, span, .. } => {
                let callback = &functions[lowered_func.func];
                let location = callback.diagnostic_span().or(*span);
                known_dynamic_components.insert(lvalue_id, location);
                if callback.is_memo_callback {
                    memo_callbacks.insert(lvalue_id, callback);
                }
            }
            InstructionValue::CallExpression { callee, span, .. } => {
                if let Some(callback) = memo_callbacks.remove(&callee.identifier) {
                    // Unlike the TS implementation, some inline useMemo callbacks retain their
                    // scope. Analyze their direct call before continuing the enclosing function
                    // so the call result inherits the identity of the returned value.
                    let result = if callback.preserve_memo_callback_scope
                        && callback.params.is_empty()
                        && !callback.is_async
                        && !callback.generator
                    {
                        Some(lvalue_id)
                    } else {
                        known_dynamic_components.insert(lvalue_id, callee.span.or(*span));
                        None
                    };
                    worklist.push((steps(callback), result));
                } else {
                    known_dynamic_components.insert(lvalue_id, callee.span.or(*span));
                }
            }
            InstructionValue::NewExpression { callee, span, .. } => {
                known_dynamic_components.insert(lvalue_id, callee.span.or(*span));
            }
            InstructionValue::MethodCall { property, span, .. } => {
                known_dynamic_components.insert(lvalue_id, property.span.or(*span));
            }
            InstructionValue::LoadLocal { place, .. }
            | InstructionValue::LoadContext { place, .. } => {
                if let Some(span) = known_dynamic_components.get(&place.identifier) {
                    known_dynamic_components.insert(lvalue_id, *span);
                }
            }
            InstructionValue::StoreLocal { lvalue, value: val, .. }
            | InstructionValue::StoreContext { lvalue, value: val, .. } => {
                if let Some(span) = known_dynamic_components.get(&val.identifier) {
                    let span = *span;
                    known_dynamic_components.insert(lvalue_id, span);
                    known_dynamic_components.insert(lvalue.place.identifier, span);
                }
            }
            InstructionValue::JsxExpression { tag: JsxTag::Place(tag_place), .. } => {
                if let Some(location) = known_dynamic_components.get(&tag_place.identifier) {
                    let diagnostic =
                        diagnostics::static_component_during_render(tag_place.span, *location);
                    error.push(diagnostic);
                }
            }
            _ => {}
        }
    }

    error
}
