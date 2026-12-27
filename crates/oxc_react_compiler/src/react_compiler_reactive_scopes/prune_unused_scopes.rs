// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! PruneUnusedScopes — converts scopes without outputs into regular blocks.
//!
//! Corresponds to `src/ReactiveScopes/PruneUnusedScopes.ts`.

use std::mem::replace;

use oxc_allocator::ArenaVec;
use oxc_diagnostics::OxcDiagnostic;

use crate::{
    react_compiler_hir::{
        PrunedReactiveScopeBlock, ReactiveFunction, ReactiveScope, ReactiveScopeBlock,
        ReactiveStatement, ReactiveTerminal, ReactiveTerminalStatement, ScopeId,
        environment::Environment,
    },
    react_compiler_reactive_scopes::visitors::{
        ReactiveFunctionTransform, Transformed, transform_reactive_function,
    },
};

struct State {
    has_return_statement: bool,
}

/// Converts scopes without outputs into pruned-scopes (regular blocks).
/// TS: `pruneUnusedScopes`
pub fn prune_unused_scopes<'a>(
    func: &mut ReactiveFunction<'a>,
    env: &Environment<'a>,
) -> Result<(), OxcDiagnostic> {
    let mut transform = Transform { env };
    let mut state = State { has_return_statement: false };
    transform_reactive_function(func, &mut transform, &mut state)
}

struct Transform<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a, 'e> ReactiveFunctionTransform<'a> for Transform<'a, 'e> {
    type State = State;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_terminal(
        &mut self,
        stmt: &mut ReactiveTerminalStatement<'a>,
        state: &mut State,
    ) -> Result<(), OxcDiagnostic> {
        self.traverse_terminal(stmt, state)?;
        if matches!(stmt.terminal, ReactiveTerminal::Return { .. }) {
            state.has_return_statement = true;
        }
        Ok(())
    }

    fn transform_scope(
        &mut self,
        scope: &mut ReactiveScopeBlock<'a>,
        _state: &mut State,
    ) -> Result<Transformed<ReactiveStatement<'a>>, OxcDiagnostic> {
        let mut scope_state = State { has_return_statement: false };
        self.visit_scope(scope, &mut scope_state)?;

        let alloc = self.env.allocator;
        let scope_id = scope.scope;
        let scope_data = &self.env.scopes[scope_id];

        if !scope_state.has_return_statement
            && scope_data.reassignments.is_empty()
            && (scope_data.declarations.is_empty() || !has_own_declaration(scope_data, scope_id))
        {
            // Replace with pruned scope
            Ok(Transformed::Replace(ReactiveStatement::PrunedScope(PrunedReactiveScopeBlock {
                scope: scope.scope,
                instructions: replace(&mut scope.instructions, ArenaVec::new_in(&alloc)),
            })))
        } else {
            Ok(Transformed::Keep)
        }
    }
}

/// Does the scope block declare any values of its own?
/// Returns false if all declarations are propagated from nested scopes.
/// TS: `hasOwnDeclaration`
fn has_own_declaration(scope_data: &ReactiveScope, scope_id: ScopeId) -> bool {
    for (_, decl) in &scope_data.declarations {
        if decl.scope == scope_id {
            return true;
        }
    }
    false
}
