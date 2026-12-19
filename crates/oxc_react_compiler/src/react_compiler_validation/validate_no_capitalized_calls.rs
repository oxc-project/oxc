use cow_utils::CowUtils;
use rustc_hash::FxHashMap;

use oxc_diagnostics::OxcDiagnostic;
use oxc_str::Ident;

use crate::diagnostics;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::{HirFunction, IdentifierId, InstructionValue, PropertyLiteral};
use oxc_span::Span;

/// Validates that capitalized functions are not called directly (they should be rendered as JSX).
///
/// Port of ValidateNoCapitalizedCalls.ts.
pub fn validate_no_capitalized_calls(
    func: &HirFunction,
    env: &mut Environment,
) -> Result<(), OxcDiagnostic> {
    let mut capital_load_globals: FxHashMap<IdentifierId, Ident> = FxHashMap::default();
    let mut capitalized_properties: FxHashMap<IdentifierId, (Ident, Option<Span>)> =
        FxHashMap::default();

    for (_block_id, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            let lvalue_id = instr.lvalue.identifier;
            let value = &instr.value;

            match value {
                InstructionValue::LoadGlobal { binding, .. } => {
                    let name = binding.name();
                    let name_str = name.as_str();
                    if !name_str.is_empty()
                        && name_str.starts_with(|c: char| c.is_ascii_uppercase())
                        // We don't want to flag CONSTANTS()
                        && name_str != name_str.cow_to_uppercase()
                        && !env.globals().contains_key(name_str)
                        && !env
                            .config
                            .validate_no_capitalized_calls
                            .as_ref()
                            .is_some_and(|entries| entries.iter().any(|e| e == name_str))
                        && !env
                            .config
                            .validate_no_capitalized_calls_pattern
                            .as_ref()
                            .is_some_and(|pattern| pattern.is_match(name_str))
                    {
                        capital_load_globals.insert(lvalue_id, name);
                    }
                }
                InstructionValue::CallExpression { callee, .. } => {
                    let callee_id = callee.identifier;
                    if let Some(callee_name) = capital_load_globals.get(&callee_id) {
                        env.record_error(diagnostics::capitalized_call(callee_name, callee.span))?;
                        continue;
                    }
                }
                InstructionValue::PropertyLoad {
                    property: PropertyLiteral::String(prop_name),
                    property_span,
                    ..
                } => {
                    // Match LoadGlobal: skip ALL-CAPS names (`Date.UTC`).
                    if prop_name.starts_with(|c: char| c.is_ascii_uppercase())
                        && prop_name.as_str() != prop_name.cow_to_uppercase()
                    {
                        capitalized_properties.insert(lvalue_id, (*prop_name, *property_span));
                    }
                }
                InstructionValue::MethodCall { property, .. } => {
                    let property_id = property.identifier;
                    if let Some((prop_name, property_span)) =
                        capitalized_properties.get(&property_id)
                    {
                        env.record_error(diagnostics::capitalized_call(
                            prop_name,
                            property_span.or(property.span),
                        ))?;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}
