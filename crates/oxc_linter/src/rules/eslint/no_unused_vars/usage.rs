//! This module contains logic for checking if any [`Reference`]s to a
//! [`Symbol`] are considered a usage.

use itertools::Itertools;

use oxc_ast::{AstKind, AstType, ast::*};
use oxc_semantic::{AstNode, NodeId, Reference, ScopeId, SymbolFlags, SymbolId};
use oxc_span::{GetSpan, Span};

use super::{NoUnusedVars, Symbol, ignored::FoundStatus};

impl<'a> Symbol<'_, 'a> {
    // =========================================================================
    // ==================== ENABLE/DISABLE USAGE SUB-CHECKS ====================
    // =========================================================================

    // NOTE(@don): all of these should be `#[inline]` and `const`. by inlining
    // it, rustc should be able to detect redundant flag checks and optimize
    // them away. Note that I haven't actually checked the assembly output to
    // confirm this; if you are reading this and decide to do so, please let me
    // know the results.

    /// 1. Imported functions will never have calls to themselves within their
    ///    own declaration since they are declared outside the current module
    /// 2. Catch variables are always parameter-like and will therefore never have
    ///    a function declaration.
    #[inline]
    fn is_maybe_callable(&self) -> bool {
        // NOTE: imports are technically callable, but that call will never
        // occur within its own declaration since it's declared in another
        // module.
        const IMPORT: SymbolFlags = SymbolFlags::Import.union(SymbolFlags::TypeImport);
        // note: intentionally do not use `SymbolFlags::is_type` here, since that
        // can return `true` for values
        const TYPE: SymbolFlags =
            SymbolFlags::TypeAlias.union(SymbolFlags::TypeParameter).union(SymbolFlags::Interface);
        const ENUM: SymbolFlags = SymbolFlags::Enum.union(SymbolFlags::EnumMember);
        const NAMESPACE_LIKE: SymbolFlags =
            SymbolFlags::NamespaceModule.union(SymbolFlags::ValueModule);

        !self.flags().intersects(
            IMPORT.union(TYPE).union(ENUM).union(NAMESPACE_LIKE).union(SymbolFlags::CatchVariable),
        )
    }

    /// Note: we still need to check for reassignments to const variables since
    /// eslint's original rule requires it. Const reassignments are not a syntax
    /// error in JavaScript, only TypeScript.
    #[inline]
    fn is_possibly_reassignable(&self) -> bool {
        self.flags().is_variable()
    }

    /// Check if this [`Symbol`] is definitely reassignable.
    ///
    /// Examples of non-reassignable symbols are:
    /// - function declarations
    /// - classes
    /// - enums
    /// - types (interfaces, type aliases)
    /// - const variables
    /// - imports
    ///
    /// Examples of reassinable symbols are:
    /// - `var` and `let` variable declarations
    /// - function parameters
    #[inline]
    fn is_definitely_reassignable_variable(&self) -> bool {
        let f = self.flags();
        f.is_variable() && !f.contains(SymbolFlags::ConstVariable.union(SymbolFlags::Function))
    }

    /// Checks if this [`Symbol`] could be used as a type reference within its
    /// own declaration.
    ///
    /// This does _not_ imply this symbol is a type (negative cases include type
    /// imports, type parameters, etc).
    #[inline]
    fn could_have_type_reference_within_own_decl(&self) -> bool {
        #[rustfmt::skip]
        const TYPE_DECLS: SymbolFlags = SymbolFlags::TypeAlias
            .union(SymbolFlags::Interface)
            .union(SymbolFlags::Class);

        self.flags().intersects(TYPE_DECLS)
    }

    // =========================================================================
    // ============================= USAGE CHECKS ==============================
    // =========================================================================

    /// Check if this [`Symbol`] has any [`Reference`]s that are considered a usage.
    pub fn has_usages(&self, options: &NoUnusedVars) -> bool {
        if self.is_function_or_class_declaration_used() {
            return true;
        }

        // Use symbol flags to skip the usage checks we are certain don't need
        // to be run.
        let do_reassignment_checks = self.is_possibly_reassignable();
        let mut has_writes = None;
        let do_type_self_usage_checks = self.could_have_type_reference_within_own_decl();
        let do_self_call_check = self.is_maybe_callable();
        let do_discarded_read_checks = self.is_definitely_reassignable_variable();

        for reference in self.references() {
            // Resolved references should always contain the id of the symbol
            // they are referencing. By making this an assertion instead of a
            // debug assertion, the rust compiler can optimize away None checks
            // performed down the line.
            assert!(
                reference.symbol_id().is_some(),
                "Resolved reference to symbol {:?} is missing a symbol id",
                self.id()
            );
            assert!(reference.symbol_id().is_some_and(|id| id == self.id()));

            // ====================== Write usage checks =======================

            if reference.is_write() {
                if do_reassignment_checks
                    && (self.is_assigned_to_ignored_destructure(reference, options)
                        || self.is_used_in_for_of_loop(reference))
                {
                    return true;
                }

                // references can be both reads & writes. If this is only a
                // write, we don't need to perform any read usage checks.
                if !reference.is_read() {
                    continue;
                }
            }

            // ======================= Type usage checks =======================

            if reference.is_type() {
                // e.g. `type Foo = Array<Foo>`
                if do_type_self_usage_checks && self.is_type_self_usage(reference) {
                    continue;
                }

                // ```ts
                // const foo = 123;
                // export type Foo = typeof foo
                // ```
                if options.report_vars_only_used_as_types
                    && !self.flags().intersects(SymbolFlags::TypeImport.union(SymbolFlags::Import))
                    && self.reference_contains_type_query(reference)
                {
                    continue;
                }
                // ```
                // function foo(): foo { }
                // ```
                if self
                    .get_ref_relevant_node(reference)
                    .is_some_and(|node| self.declaration().span().contains_inclusive(node.span()))
                {
                    continue;
                }

                return true;
            }

            // ======================= Read usage checks =======================

            // A read outside a variable's only declaration cannot be part of a
            // self-assignment or recursive initializer unless the binding is written.
            if do_reassignment_checks
                && !self.flags().is_function()
                && !self.flags().is_class()
                && !self.declaration().span().contains_inclusive(self.get_ref_span(reference))
                && self.scoping().symbol_redeclarations(self.id()).is_empty()
                && !*has_writes.get_or_insert_with(|| self.references().any(Reference::is_write))
            {
                if do_discarded_read_checks && self.is_discarded_read(reference) {
                    continue;
                }
                return true;
            }

            // e.g. `let a = 0; a = a + 1`
            if do_reassignment_checks && self.is_self_reassignment(reference) {
                continue;
            }

            // e.g. reference on `a` in expression `let a = 0; let b = (a++, 0);`
            if do_discarded_read_checks && self.is_discarded_read(reference) {
                continue;
            }

            // e.g. `function foo() { foo() }`
            if do_self_call_check && self.is_self_call(reference) {
                continue;
            }

            return true;
        }

        false
    }

    /// Checks for references within for..in and for..of conditions (not
    /// bodies). These are always considered usages since their removal would
    /// introduce syntax and/or semantic errors.
    ///
    /// ## Examples
    /// ```ts
    /// // should return true
    /// var a;
    /// for (a in obj) {}
    /// for (a of iter) {}
    ///
    /// // should return false
    /// var b;
    /// for (let a in obj) { fn(b) }
    /// for (let a of iter) { fn(b) }
    /// ```
    fn is_used_in_for_of_loop(&self, reference: &Reference) -> bool {
        for parent in self.nodes().ancestors(reference.node_id()) {
            match parent.kind() {
                AstKind::ParenthesizedExpression(_)
                | AstKind::IdentifierReference(_)
                | AstKind::ComputedMemberExpression(_)
                | AstKind::StaticMemberExpression(_)
                | AstKind::PrivateFieldExpression(_) => {}
                AstKind::ForInStatement(ForInStatement { body, .. })
                | AstKind::ForOfStatement(ForOfStatement { body, .. }) => match body {
                    Statement::ReturnStatement(_) => return true,
                    Statement::BlockStatement(b) => {
                        return b
                            .body
                            .first()
                            .is_some_and(|s| matches!(s, Statement::ReturnStatement(_)));
                    }
                    _ => return false,
                },
                _ => return false,
            }
        }

        false
    }

    /// Does this variable have a name that is ignored by the destructuring
    /// pattern, and is also assigned inside a destructure?
    ///
    /// ```ts
    /// let a, _b;
    /// [a, _b] = [1, 2];
    /// //  ^^ this should be ignored
    ///
    /// console.log(a)
    /// ```
    fn is_assigned_to_ignored_destructure(
        &self,
        reference: &Reference,
        options: &NoUnusedVars,
    ) -> bool {
        // Return early if no destructure ignores are configured.
        if !options.should_search_destructures() {
            return false;
        }

        for parent in self.nodes().ancestor_kinds(reference.node_id()) {
            match parent {
                AstKind::IdentifierReference(_)
                | AstKind::StaticMemberExpression(_)
                | AstKind::PrivateFieldExpression(_)
                | AstKind::ComputedMemberExpression(_)
                | AstKind::AssignmentTargetPropertyIdentifier(_)
                | AstKind::AssignmentTargetPropertyProperty(_) => {}
                AstKind::AssignmentExpression(assignment) => {
                    return options.is_ignored_assignment_target(self, &assignment.left).is_some();
                }
                // Needs to be checked separately from AssignmentTarget due to
                // weird heritage bug for object assignment patterns.
                // when iterating over parents, after an
                // ObjectAssignmentTarget, the next parent will be the rest
                // expression instead of the top-level AssignmentTarget
                AstKind::ObjectAssignmentTarget(obj) => {
                    match options.search_obj_assignment_target(self, obj) {
                        FoundStatus::Ignored(_) => return true,
                        FoundStatus::NotIgnored => return false,
                        FoundStatus::NotFound => {}
                    }
                }
                AstKind::ArrayAssignmentTarget(arr) => {
                    match options.search_array_assignment_target(self, arr) {
                        FoundStatus::Ignored(_) => return true,
                        FoundStatus::NotIgnored => return false,
                        FoundStatus::NotFound => {}
                    }
                }
                _ => {
                    return false;
                }
            }
        }
        false
    }

    /// Checks for self-usages in type declarations.
    ///
    /// ## Examples
    ///
    /// ```ts
    /// // should return true
    /// type Foo = Foo
    /// type Foo = Array<Foo>
    /// type Unbox<B> = B extends Box<infer R> ? Unbox<R> : B
    ///
    /// // should return false
    /// type Foo = Bar
    /// type Foo = Array<Bar>
    /// ```
    fn is_type_self_usage(&self, reference: &Reference) -> bool {
        for parent in self.iter_relevant_parents_of(reference.node_id()).map(AstNode::kind) {
            match parent {
                AstKind::TSTypeAliasDeclaration(decl) => {
                    return self == &decl.id;
                }
                // definitely not within a type alias, we can be sure this isn't
                // a self-usage. Safe CPU cycles by breaking early.
                // NOTE: we cannot short-circuit on functions since they could
                // be methods with annotations referencing the type they're in.
                // e.g.:
                // - `type Foo = { bar(): Foo }`
                // - `class Foo { static factory(): Foo { return new Foo() } }`
                AstKind::TSExternalModuleDeclaration(_)
                | AstKind::TSNamespaceDeclaration(_)
                | AstKind::TSGlobalDeclaration(_)
                | AstKind::VariableDeclaration(_)
                | AstKind::VariableDeclarator(_)
                | AstKind::ExportDeclaration(_)
                | AstKind::ExportNamedDeclaration(_)
                | AstKind::ExportFromDeclaration(_)
                | AstKind::ExportDefaultDeclaration(_)
                | AstKind::ExportAllDeclaration(_)
                | AstKind::Program(_)
                // It refers to value bindings, not types
                | AstKind::TSTypeQuery(_) => {
                    return false;
                }

                AstKind::CallExpression(_) | AstKind::BinaryExpression(_) => {
                    // interfaces/type aliases cannot have value expressions
                    // within their declarations, so we know we're not in one.
                    // However, classes can.
                    if self.flags().is_class() {
                        continue;
                    }
                    return false;
                }

                // `interface LinkedList<T> { next?: LinkedList<T> }`
                AstKind::TSInterfaceDeclaration(iface) => {
                    return self.flags().is_interface() && self == &iface.id;
                }

                // `class Foo { bar(): Foo }`
                AstKind::Class(class) => {
                    return self.flags().is_class()
                        && class.id.as_ref().is_some_and(|id| self == id);
                }

                _ => {},
            }
        }
        false
    }

    /// Checks if this formal parameter is used in a TypeScript return type predicate.
    pub fn is_used_in_return_type_predicate(&self) -> bool {
        if !matches!(
            self.declaration().kind(),
            AstKind::FormalParameter(_) | AstKind::FormalParameterRest(_)
        ) {
            return false;
        }

        for parent in self.iter_parents().map(AstNode::kind) {
            match parent {
                AstKind::Function(func) => {
                    return self
                        .return_type_predicate_references_symbol(func.return_type.as_deref());
                }
                AstKind::ArrowFunctionExpression(expr) => {
                    return self
                        .return_type_predicate_references_symbol(expr.return_type.as_deref());
                }
                AstKind::Program(_) => return false,
                _ => {}
            }
        }

        false
    }

    fn return_type_predicate_references_symbol(
        &self,
        return_type: Option<&TSTypeAnnotation<'a>>,
    ) -> bool {
        let Some(TSTypeAnnotation { type_annotation: TSType::TSTypePredicate(predicate), .. }) =
            return_type
        else {
            return false;
        };

        matches!(
            &predicate.parameter_name,
            TSTypePredicateName::Identifier(identifier) if identifier.name == self.name()
        )
    }

    /// Checks if a read reference is only ever used to modify itself.
    ///
    /// ## Algorithm
    /// This algorithm is a little confusing, so here's how it works:
    ///
    /// A reference can be a self reassignment that is used by others or not.
    /// For example:
    /// ```ts
    /// let a = 0; a = a + 1
    /// //         ^^^^^^^^^ self reassignment, only used by itself.
    /// let a = 0, b = 0; b = a = a + 1
    /// //                    ^^^^^^^^^ self reassignment, but used by another variable.
    /// ```
    ///
    /// Initially, all references are assumed to be used by others. This allows
    /// for code like `let a = 0; a`, but bans code like `let a = 0; a++`;
    ///
    /// - We encounter a node proving that the reference is absolutely used by
    ///   another variable, we return `false` immediately.
    /// - When we encounter an AST node that updates the value of the symbol this
    ///   reference is for, such as an [`AssignmentExpression`] with the symbol on
    ///   the LHS or a mutating [`UnaryExpression`], we mark the reference as not
    ///   being used by others.
    /// - When we encounter a node where we are sure the value produced by an
    ///   expression will no longer be used, such as an [`ExpressionStatement`],
    ///   we end our search. This is because expression statements produce a
    ///   value and then discard it. In these cases, we return `true` if the
    ///   reference was not used by others, or `false` if it was.
    ///
    /// ## Examples
    /// ```text
    /// let a = 0;
    /// // should return true
    /// a++;
    /// a = a + 1;
    /// a ||= 1;
    ///
    /// // should return false
    /// let b = a;
    /// if (a++) {}
    /// function f() { return a }
    /// ```
    fn is_self_reassignment(&self, reference: &Reference) -> bool {
        if reference.symbol_id().is_none() {
            debug_assert!(
                false,
                "is_self_reassignment() should only be called on resolved symbol references"
            );
            return true;
        }

        // Have we seen this reference be used to update the value of another
        // symbol, or for some other logically-relevant purpose?
        let mut is_used_by_others = true;
        let mut saw_self_update = false;
        let mut is_discarded_self_update = false;
        let ref_span = self.get_ref_span(reference);

        for node in self.nodes().ancestors(reference.node_id()) {
            match node.kind() {
                // references used in declaration of another variable are definitely
                // used by others
                AstKind::VariableDeclarator(_)
                | AstKind::JSXExpressionContainer(_)
                | AstKind::PropertyDefinition(_) => {
                    // definitely used, short-circuit
                    return false;
                }
                AstKind::FormalParameter(_) if saw_self_update => {
                    return self.is_discarded_read(reference);
                }
                AstKind::CallExpression(call_expr)
                    if call_expr.arguments_span().is_some_and(|span| {
                        span.contains_inclusive(self.nodes().get_node(reference.node_id()).span())
                    }) =>
                {
                    return false;
                }
                AstKind::NewExpression(new_expr)
                    if new_expr.callee.span().contains_inclusive(ref_span)
                        || new_expr
                            .arguments_span()
                            .is_some_and(|span| span.contains_inclusive(ref_span)) =>
                {
                    return false;
                }
                // e.g. `import(\`./mod.js?v=${++n}\`)`, the specifier is
                // always evaluated regardless of what happens to the import
                AstKind::ImportExpression(import_expr)
                    if import_expr.source.span().contains_inclusive(ref_span)
                        || import_expr
                            .options
                            .as_ref()
                            .is_some_and(|options| options.span().contains_inclusive(ref_span)) =>
                {
                    return false;
                }
                AstKind::ComputedMemberExpression(_)
                | AstKind::StaticMemberExpression(_)
                | AstKind::PrivateFieldExpression(_) => {
                    is_used_by_others = true;
                }
                // When symbol is being assigned a new value, we flag the reference
                // as only affecting itself until proven otherwise.
                AstKind::UpdateExpression(UpdateExpression { argument, .. })
                    // `for (let x = 0; x++; ) {}` is valid usage, as the loop body running is a side-effect
                    if !self.is_in_for_loop_test_or_update(node.id(), ref_span) => {
                        // `a.b++` or `a[b] + 1` are not reassignment of `a`
                        let is_member_expr = argument.is_member_expression()
                            || argument
                                .get_expression()
                                .is_some_and(|e| e.get_inner_expression().is_member_expression());
                        if !is_member_expr {
                            is_used_by_others = false;
                            saw_self_update = true;
                            if self.is_unused_expression(node.id()) {
                                is_discarded_self_update = true;
                            }
                        }
                    }
                // RHS usage when LHS != reference's symbol is definitely used by
                // others
                AstKind::AssignmentExpression(AssignmentExpression { left, operator, .. }) => {
                    match left {
                        AssignmentTarget::AssignmentTargetIdentifier(id) => {
                            if self.scoping().get_reference(id.reference_id()).symbol_id()
                                == Some(self.id())
                            {
                                // Compare *variable scopes* (the nearest function / TS module / class‑static block).
                                //
                                // If the variable scope is the same, the the variable is still unused
                                // ```ts
                                // let cancel = () => {};
                                // {                      // plain block
                                //   cancel = cancel?.(); // `cancel` is unused
                                // }
                                // ```
                                //
                                // If the variable scope is different, the read can be observed later, so it counts as a real usage:
                                // ```ts
                                // let cancel = () => {};
                                // function foo() {        // new var‑scope
                                //   cancel = cancel?.();  // `cancel` is used
                                // }
                                // ```
                                //
                                // The left side of a compound assignment such as `a += 1;` reads `a`
                                // only to update `a`. If the result is discarded, this read is not a
                                // usage in any variable scope. ESLint does the same. A logical
                                // assignment such as `a ||= 1` keeps the variable scope check.
                                let is_discarded_compound_self_update = id.node_id()
                                    == reference.node_id()
                                    && !operator.is_assign()
                                    && !operator.is_logical()
                                    && self.is_unused_expression(node.id());
                                if is_discarded_compound_self_update {
                                    is_discarded_self_update = true;
                                } else if self
                                    .get_parent_variable_scope(Symbol::get_ref_scope(reference))
                                    != self.get_parent_variable_scope(self.scope_id())
                                {
                                    return false;
                                }
                                is_used_by_others = false;
                            } else {
                                return false;
                            }
                        }
                        AssignmentTarget::TSAsExpression(v)
                            if v.expression.is_member_expression() =>
                        {
                            return false;
                        }
                        AssignmentTarget::TSSatisfiesExpression(v)
                            if v.expression.is_member_expression() =>
                        {
                            return false;
                        }
                        AssignmentTarget::TSNonNullExpression(v)
                            if v.expression.is_member_expression() =>
                        {
                            return false;
                        }
                        AssignmentTarget::TSTypeAssertion(v)
                            if v.expression.is_member_expression() =>
                        {
                            return false;
                        }

                        // variable is being used to index another variable, this is
                        // always a usage
                        // todo: check self index?
                        match_member_expression!(AssignmentTarget) => return false,
                        _ => {}
                    }
                }
                // `if (i++ === 0) { /* ... */ }`
                AstKind::IfStatement(IfStatement { test, .. })
                | AstKind::WhileStatement(WhileStatement { test, .. })
                | AstKind::DoWhileStatement(DoWhileStatement { test, .. })
                    if test.span().contains_inclusive(ref_span) =>
                {
                    return false;
                }
                AstKind::ConditionalExpression(expr)
                    if expr.test.span().contains_inclusive(ref_span) =>
                {
                    is_used_by_others = true;
                }
                AstKind::LogicalExpression(expr)
                    if expr.left.span().contains_inclusive(ref_span) =>
                {
                    is_used_by_others = true;
                }
                AstKind::SwitchStatement(stmt)
                    if stmt.discriminant.span().contains_inclusive(ref_span) =>
                {
                    return false;
                }

                AstKind::SwitchCase(case)
                    if case
                        .test
                        .as_ref()
                        .is_some_and(|test| test.span().contains_inclusive(ref_span)) =>
                {
                    return false;
                }

                // expression is over, save cycles by breaking
                // todo: do we need to check if variable is used as iterator in
                // loops?
                AstKind::ForInStatement(_)
                | AstKind::ForOfStatement(_)
                | AstKind::WhileStatement(_) => break,
                // An expression statement discards its value, so stop here. This is also
                // true in a returned callback, such as `return () => { foo++; }`.
                AstKind::ExpressionStatement(_) => {
                    if !is_discarded_self_update && self.is_in_loop_body(node.id()) {
                        return false;
                    }
                    break;
                }
                AstKind::Function(f) if f.is_declaration() => break,
                // implicit return in an arrow function
                AstKind::ArrowFunctionExpression(f) if f.is_expression() => {
                    return false;
                }
                AstKind::ReturnStatement(_) => {
                    match self.get_nearest_function(node.id()) {
                        // We're definitely in a function (assuming valid
                        // syntax) so that means we're in an anonymous function,
                        // which is definitely not the current symbol ∴ not the
                        // current symbol ∴ not a self-reassignment
                        None => return false,
                        // Is this a return within the same function being declared?
                        Some(id) => return self.id() == id,
                    };
                }
                // function* foo() {
                //    let a = 1;
                //    a = yield a // <- still considered used b/c it's propagated to the caller
                // }
                AstKind::YieldExpression(_) => return false,
                _ => { /* continue up tree */ }
            }
        }

        !is_used_by_others
    }

    /// Returns `true` if the value of the expression at `node_id` is discarded:
    /// the expression is an expression statement, an item of a sequence
    /// expression that is not the last item, or the last item of a sequence
    /// expression whose own value is discarded. This follows
    /// `isUnusedExpression` in ESLint.
    ///
    /// ```ts
    /// a += 1;          // discarded
    /// (a += 1, 0);     // discarded
    /// (0, a += 1);     // discarded
    /// f(a += 1);       // used
    /// x = (0, a += 1); // used
    /// ```
    fn is_unused_expression(&self, node_id: NodeId) -> bool {
        let mut span = self.nodes().get_node(node_id).span();
        for parent in self.nodes().ancestors(node_id) {
            match parent.kind() {
                AstKind::ExpressionStatement(_) => return true,
                AstKind::ParenthesizedExpression(_) => {}
                AstKind::SequenceExpression(seq) => {
                    if seq.expressions.last().is_none_or(|last| last.span() != span) {
                        return true;
                    }
                }
                _ => return false,
            }
            span = parent.span();
        }
        false
    }

    /// Check if a [`AstNode`] is within the test or update section of a for loop.
    fn is_in_for_loop_test_or_update(&self, node_id: NodeId, node_span: Span) -> bool {
        for parent in self.iter_relevant_parents_of(node_id).map(AstNode::kind) {
            match parent {
                AstKind::ForStatement(for_stmt) => {
                    return for_stmt
                        .test
                        .as_ref()
                        .is_some_and(|test| test.span().contains_inclusive(node_span))
                        || for_stmt
                            .update
                            .as_ref()
                            .is_some_and(|update| update.span().contains_inclusive(node_span));
                }
                x if x.is_statement() => return false,
                _ => {}
            }
        }
        false
    }

    /// Check if a [`AstNode`] is within the body of a loop that may execute
    /// more than once.
    fn is_in_loop_body(&self, node_id: NodeId) -> bool {
        let node_span = self.nodes().get_node(node_id).span();
        for parent in self.iter_relevant_parents_of(node_id).map(AstNode::kind) {
            match parent {
                AstKind::ForStatement(for_stmt) => {
                    return for_stmt.body.span().contains_inclusive(node_span);
                }
                AstKind::ForInStatement(for_stmt) => {
                    return for_stmt.body.span().contains_inclusive(node_span);
                }
                AstKind::ForOfStatement(for_stmt) => {
                    return for_stmt.body.span().contains_inclusive(node_span);
                }
                AstKind::WhileStatement(while_stmt) => {
                    return while_stmt.body.span().contains_inclusive(node_span);
                }
                AstKind::DoWhileStatement(do_while_stmt) => {
                    return do_while_stmt.body.span().contains_inclusive(node_span);
                }
                AstKind::Function(_)
                | AstKind::ArrowFunctionExpression(_)
                | AstKind::Program(_) => return false,
                _ => {}
            }
        }
        false
    }

    /// Returns `true` for read references where we are confident the read is
    /// discarded (and therefore never used). Right now, this is only covers
    /// expressions within [`SequenceExpression`]s that are not in the last position.
    ///
    /// ```ts
    /// let a = 0; let b = (a, 0); // a is discarded
    /// let a = 1, b = 0; let c = (b = a, 0); // a is not discarded b/c it updates b
    /// ```
    ///
    /// Maybe we'll eventually handle cases like this:
    /// ```ts
    /// let a = 0;
    /// a; // not really used
    /// ```
    ///
    /// but doing so requires us to know if a read has side effects, which we
    /// can't do confidently without type information. For example, this read
    /// calls a getter that mutates state:
    ///
    /// ```ts
    /// global.x = 0;
    /// let foo = {
    ///     get bar() {
    ///         global.x += 1;
    ///         return global.x;
    ///     }
    /// };
    ///
    /// foo.bar;
    /// ```
    fn is_discarded_read(&self, reference: &Reference) -> bool {
        if !self.nodes().contains(AstType::SequenceExpression) {
            return false;
        }

        let mut is_call_result = false;
        for (parent, grandparent) in
            self.iter_relevant_parent_and_grandparent_kinds(reference.node_id())
        {
            let ref_span = || self.get_ref_span(reference);

            if match parent {
                AstKind::Function(_) | AstKind::ArrowFunctionExpression(_) => true,
                AstKind::PropertyDefinition(property) => {
                    !property.r#static
                        && property
                            .value
                            .as_ref()
                            .is_some_and(|value| value.span().contains_inclusive(ref_span()))
                }
                AstKind::AccessorProperty(property) => {
                    !property.r#static
                        && property
                            .value
                            .as_ref()
                            .is_some_and(|value| value.span().contains_inclusive(ref_span()))
                }
                _ => false,
            } {
                is_call_result = false;
            }

            match (parent, grandparent) {
                // (foo.bar = new Foo(a), f(b))
                // `a` should not be considered discarded
                // first branch happens when reference is a function call,
                // second one happens when reference is an argument to a
                // function call
                (
                    AstKind::IdentifierReference(id),
                    AstKind::CallExpression(_) | AstKind::NewExpression(_),
                ) => {
                    if id.span == ref_span() {
                        is_call_result = true;
                        continue;
                    }
                    break;
                }
                (_, AstKind::CallExpression(_) | AstKind::NewExpression(_))
                | (
                    // in `(acc[item.action]++, acc)`, reference to `item` should still be considered
                    // used, even though it's not in the last position of the sequence.
                    // However, in `(a++, 0)`, `a` should be considered discarded.
                    // We detect this by checking if there's a MemberExpression in the parent chain.
                    AstKind::ComputedMemberExpression(_)
                    | AstKind::StaticMemberExpression(_)
                    | AstKind::PrivateFieldExpression(_),
                    // Note: AssignmentExpression is NOT needed here because we already handle it.
                    AstKind::UpdateExpression(_),
                ) => break,
                // (AstKind::FunctionBody(_), _) => return true,
                // in `(x = a, 0)`, reference to `a` should still be considered
                // used. Note that this branch must come before the sequence
                // expression check.
                (AstKind::AssignmentExpression(assignment), _) if self != &assignment.left => break,
                (AstKind::ConditionalExpression(cond), _)
                    if cond.test.span().contains_inclusive(ref_span()) =>
                {
                    return false;
                }
                // The left operand controls whether the right operand is evaluated,
                // even if the logical expression's result is discarded.
                (AstKind::LogicalExpression(expr), _)
                    if expr.left.span().contains_inclusive(ref_span()) =>
                {
                    return false;
                }
                // Reading a property consumes its object and key, even if the
                // member expression's result is discarded.
                (
                    AstKind::ComputedMemberExpression(_)
                    | AstKind::StaticMemberExpression(_)
                    | AstKind::PrivateFieldExpression(_),
                    _,
                ) => return false,
                // x instanceof Foo && (a = x)
                (AstKind::BinaryExpression(expr), _)
                    if expr.operator.is_relational()
                        && expr.left.span().contains_inclusive(ref_span())
                        && expr.right.get_inner_expression().is_assignment() =>
                {
                    return false;
                }
                (parent, AstKind::SequenceExpression(seq)) => {
                    if is_call_result
                        || matches!(
                            parent,
                            AstKind::AwaitExpression(_)
                                | AstKind::YieldExpression(_)
                                | AstKind::ChainExpression(_)
                        )
                    {
                        continue;
                    }

                    debug_assert!(
                        !seq.expressions.is_empty(),
                        "empty SequenceExpressions should be a parse error."
                    );
                    let Some(last) = seq.expressions.last() else {
                        continue;
                    };
                    // "parent" won't always have the same span as "last" even
                    // if it's in the last position since some nodes are
                    // skipped. This means an equality check cannot be used here.
                    if !last.span().contains_inclusive(parent.span()) {
                        return true;
                    }
                }
                _ => {}
            }
        }

        false
    }

    /// Checks if a [`Reference`] is for a [`CallExpression`] or
    /// [`NewExpression`] for a method/function/class within its own declaration.
    /// These do not count as a usage.
    ///
    /// ## Examples
    ///
    /// ```ts
    /// function foo() { foo() };
    /// const a = () => () => { a() }
    /// class Foo { bar() { return new Foo() } }
    /// ```
    fn is_self_call(&self, reference: &Reference) -> bool {
        if self.flags().is_function() || self.flags().is_class() {
            return self.is_self_call_simple(reference);
        }

        // A function expression assigned to this binding introduces a child scope.
        // A read in the binding's own scope cannot be inside that function.
        if reference.scope_id() == self.scope_id() {
            return false;
        }

        self.get_ref_relevant_node(reference)
            .is_some_and(|node| self.is_self_function_expr_assignment(node))
    }

    fn is_self_function_expr_assignment(&self, ref_node: &AstNode<'a>) -> bool {
        let mut is_self_assignment = false;

        for (parent, grandparent) in self.iter_relevant_parent_and_grandparent_kinds(ref_node.id())
        {
            if is_self_assignment {
                match grandparent {
                    AstKind::CallExpression(call)
                        if !call.callee.span().contains_inclusive(parent.span()) =>
                    {
                        return false;
                    }
                    AstKind::NewExpression(new)
                        if !new.callee.span().contains_inclusive(parent.span()) =>
                    {
                        return false;
                    }
                    AstKind::VariableDeclarator(decl) if self != &decl.id => return false,
                    AstKind::AssignmentExpression(assignment) if self != &assignment.left => {
                        return false;
                    }
                    _ => {}
                }
            }

            match (parent, grandparent) {
                // const a = function() {}
                (AstKind::Function(f), AstKind::VariableDeclarator(decl))
                    if f.is_expression() && self == &decl.id =>
                {
                    is_self_assignment = true;
                }
                // const a = () => {}
                (AstKind::ArrowFunctionExpression(_), AstKind::VariableDeclarator(decl))
                    if self == &decl.id =>
                {
                    is_self_assignment = true;
                }
                // let a; a = function() {}
                (AstKind::Function(f), AstKind::AssignmentExpression(assignment))
                    if f.is_expression() && self == &assignment.left =>
                {
                    is_self_assignment = true;
                }
                // let a; a = () => {}
                (
                    AstKind::ArrowFunctionExpression(_),
                    AstKind::AssignmentExpression(assignment),
                ) if self == &assignment.left => {
                    is_self_assignment = true;
                }
                _ => {}
            }
        }

        is_self_assignment
    }

    /// Checks if a reference is within a function or class declaration
    /// and refers to that same function or class itself.
    ///
    /// ```js
    /// // Function
    /// function foo() {
    ///    foo(); // Refers to the function itself, treated as a self-call
    /// }
    ///
    /// foo(); // This call expression is outside the function, not a self-call
    ///
    /// // Class
    /// class Foo {
    ///   constructor() { }
    ///   bar() {
    ///    new Foo(); // Refers to the class itself, treated as a self-call
    ///   }
    /// }
    ///
    /// new Foo(); // This new expression is outside the class, not a self-call
    /// ```
    fn is_self_call_simple(&self, reference: &Reference) -> bool {
        let redeclarations = self.scoping().symbol_redeclarations(self.id());
        if redeclarations.is_empty() {
            self.declaration().span().contains_inclusive(self.get_ref_span(reference))
        } else {
            // Syntax like `var a = 0; function a() { a() }` is legal. We need
            // to check the redeclarations to find the one that is a function
            // and use its span to check if the reference is within it.
            let span = self.get_ref_span(reference);
            redeclarations.iter().any(|decl| {
                decl.flags.intersects(SymbolFlags::Function)
                    && self.nodes().kind(decl.declaration).span().contains_inclusive(span)
            })
        }
    }

    /// Get the [`ScopeId`] where a [`Reference`] is located.
    #[inline]
    fn get_ref_scope(reference: &Reference) -> ScopeId {
        reference.scope_id()
    }

    /// Get the [`Span`] covering the [`AstNode`] containing a [`Reference`].
    #[inline]
    fn get_ref_span(&self, reference: &Reference) -> Span {
        self.nodes().get_node(reference.node_id()).kind().span()
    }

    /// Get the first "relevant" parent of the node containing a [`Reference`].
    /// 1. References (should) always point to [`IdentifierReference`] nodes,
    ///    which isn't useful for checking kinds/usage, so we want the parent
    /// 2. "relevant" nodes are non "transparent". For example, parenthesis are "transparent".
    #[inline]
    fn get_ref_relevant_node(&self, reference: &Reference) -> Option<&AstNode<'a>> {
        self.iter_relevant_parents_of(reference.node_id()).next()
    }

    /// Find the [`SymbolId`] for the nearest function declaration or expression
    /// that is a parent of `node_id`.
    fn get_nearest_function(&self, node_id: NodeId) -> Option<SymbolId> {
        // set to `true` when we find an arrow function and we want to get its
        // name from the variable its assigned to.
        let mut needs_variable_identifier = false;
        let mut child_span = self.nodes().get_node(node_id).span();
        let mut assigned_symbol_id = None;

        for parent in self.iter_relevant_parents_of(node_id) {
            match parent.kind() {
                AstKind::Function(f) => {
                    return f.id.as_ref().map(BindingIdentifier::symbol_id);
                }
                AstKind::ArrowFunctionExpression(_) => {
                    needs_variable_identifier = true;
                }
                AstKind::VariableDeclarator(decl) if needs_variable_identifier => {
                    return decl.id.get_binding_identifier().map(BindingIdentifier::symbol_id);
                }
                // An arrow assigned to a property belongs to that property, not to an enclosing
                // variable declarator. Keep scanning after a direct self-assignment because the
                // assignment expression itself may escape.
                AstKind::AssignmentExpression(assignment) if needs_variable_identifier => {
                    let symbol_id = match &assignment.left {
                        AssignmentTarget::AssignmentTargetIdentifier(id) => {
                            self.scoping().get_reference(id.reference_id()).symbol_id()
                        }
                        _ => None,
                    };
                    if symbol_id != Some(self.id()) {
                        return symbol_id;
                    }
                    assigned_symbol_id = symbol_id;
                }
                // An arrow passed to a function or constructor can be called later. An arrow used
                // as the callee is an IIFE, so continue looking for the variable storing its result.
                AstKind::CallExpression(call)
                    if needs_variable_identifier
                        && !call.callee.span().contains_inclusive(child_span) =>
                {
                    return None;
                }
                AstKind::NewExpression(new)
                    if needs_variable_identifier
                        && !new.callee.span().contains_inclusive(child_span) =>
                {
                    return None;
                }
                AstKind::IdentifierReference(id) if needs_variable_identifier => {
                    let symbol_id = self.scoping().get_reference(id.reference_id()).symbol_id();
                    if symbol_id != Some(self.id()) {
                        return symbol_id;
                    }
                    assigned_symbol_id = symbol_id;
                }
                AstKind::Program(_) => {
                    return assigned_symbol_id;
                }
                _ => {}
            }
            child_span = parent.span();
        }

        assigned_symbol_id
    }

    pub fn has_reference_used_as_type_query(&self) -> bool {
        self.references().any(|reference| self.reference_contains_type_query(reference))
    }

    fn reference_contains_type_query(&self, reference: &Reference) -> bool {
        let Some(mut node) = self.get_ref_relevant_node(reference) else {
            debug_assert!(false);
            return false;
        };

        loop {
            node = match node.kind() {
                AstKind::TSTypeQuery(_) => return true,
                AstKind::TSQualifiedName(_) | AstKind::IdentifierReference(_) => {
                    self.nodes().parent_node(node.id())
                }
                _ => return false,
            };
        }
    }

    /// Return the **variable scope** for the given `scope_id`.
    ///
    /// A variable scope is the closest ancestor scope (including `scope_id`
    /// itself) whose kind can *outlive* the current execution slice:
    ///   * function‑like scopes
    ///   * class static blocks
    ///   * TypeScript namespace/module blocks
    fn get_parent_variable_scope(&self, scope_id: ScopeId) -> ScopeId {
        self.scoping()
            .scope_ancestors(scope_id)
            .find_or_last(|scope_id| self.scoping().scope_flags(*scope_id).is_var())
            .expect("scope iterator will always contain at least one element")
    }
}
