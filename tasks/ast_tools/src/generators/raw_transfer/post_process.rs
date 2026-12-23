//! Visitor which post-processes deserializer code after minification.

use std::mem;

use rustc_hash::FxHashSet;

use oxc_allocator::{Allocator, ArenaVec, ReplaceWith};
use oxc_ast::{ast::*, builder::DummyAstBuilder};
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_span::SPAN;
use oxc_str::{Ident, IdentHashSet, static_ident};
use oxc_syntax::scope::ScopeFlags;

use super::parent::PARENT_PARAM_INDEX;

/// Name of function called by `INLINING_BARRIER();` statements
pub(super) const INLINING_BARRIER: Ident<'static> = static_ident!("INLINING_BARRIER");

/// Name of object which holds state of the file being deserialized
const STATE: Ident<'static> = static_ident!("STATE");

/// Name of deserializer functions' `pos` param
const POS: Ident<'static> = static_ident!("pos");

/// Name of local var for `pos >> 2`
const POS32: Ident<'static> = static_ident!("pos32");

/// Name of deserializer functions' `parent` param
const PARENT: Ident<'static> = static_ident!("parent");

/// Visitor which post-processes code after minification. It:
///
/// 1. Removes `INLINING_BARRIER();` statements.
/// 2. Moves reads of `STATE` properties into local vars.
/// 3. Removes `parent` params from deserializer functions, in variants without `PARENT` flag.
///
/// ## `INLINING_BARRIER();`
///
/// `INLINING_BARRIER()` calls an unknown global function, so the minifier assumes it has
/// side effects, and doesn't move code across it. In particular, it doesn't move the initializer
/// of a variable declared before an `INLINING_BARRIER();` statement into the statement after it.
///
/// Code (generated, or in a converter's `raw_deser`) can use this to call a function before
/// creating an object, and stop the minifier moving the call into the object literal:
///
/// ```js
/// // Before minification
/// var value = deserializeFoo(pos + 8);
/// INLINING_BARRIER();
/// return { type: "Bar", value, end: int32[pos32 + 1] };
/// // After minification, without `INLINING_BARRIER();`
/// return { type: "Bar", value: deserializeFoo(pos + 8), end: int32[pos32 + 1] };
/// ```
///
/// Calling the function before the object is allocated means V8 doesn't need to keep the object
/// alive across the call (spilling it to the stack). And as no GC can happen between allocating
/// the object and initializing its fields, writing the value into the object needs no
/// write barrier.
///
/// Panics if `INLINING_BARRIER` is referenced anywhere other than in an `INLINING_BARRIER();`
/// statement.
///
/// ## `STATE` reads
///
/// Moves reads of `STATE` properties into local vars, in functions which read
/// the same property more than once.
///
/// Also moves `pos >> 2` into a `pos32` local var, in functions which contain it more than once,
/// and don't write to `pos`.
///
/// ```js
/// // Before
/// const deserializeFoo = (pos) => ({
///   start: STATE.int32[pos >> 2],
///   end: STATE.int32[(pos >> 2) + 1],
/// });
/// // After
/// const deserializeFoo = (pos) => {
///   var { int32 } = STATE, pos32 = pos >> 2;
///   return { start: int32[pos32], end: int32[pos32 + 1] };
/// };
/// ```
///
/// If the function body starts with a `var` declaration, the locals are added to the start of it
/// (`var { int32 } = STATE, pos32 = pos >> 2, node = ...`), as the minifier would have done
/// if they'd been there before minification.
///
/// This reduces size of bytecode, which V8 uses to decide what to inline. And V8 only needs to
/// check the type of a local once, whereas it has to load and check `STATE.int32` again after
/// any call.
///
/// `STATE`'s properties are only written by `deserializeWith` and `resetBuffer`, before and after
/// deserialization, so they're constant while any other function runs. Functions which write to
/// `STATE`, or contain a nested function which does, are left unchanged.
///
/// Each function is processed independently. A nested function gets its own locals, and does not
/// use locals of the enclosing function, as that would force V8 to allocate a context for
/// the enclosing function on every call.
///
/// Reads in parameters' default values are not moved, as they're evaluated before function body.
///
/// Works on AST post-minification, so only reads which remain in each variant are counted.
///
/// ## `parent` params
///
/// Deserializer functions which need the parent of the value they deserialize are generated
/// with a `parent` param, and every call to them passes an argument for it.
///
/// In variants without `PARENT` flag, nothing uses the parent, but the minifier does not
/// remove unused params and arguments. For those variants, `parent_fn_names` contains the names
/// of those functions. The `parent` param is removed from each of them, and the corresponding
/// argument from each call to them.
///
/// ```js
/// // Before
/// const deserializeFoo = (pos, parent) => ({ type: "Foo", bar: deserializeBar(pos + 8, parent) });
/// // After
/// const deserializeFoo = (pos) => ({ type: "Foo", bar: deserializeBar(pos + 8) });
/// ```
///
/// Panics if `parent` is still referenced in one of those variants, as it would be unbound.
pub(super) struct PostProcess<'a, 'p> {
    ast: DummyAstBuilder<'a>,
    /// Reads of `STATE` in the function currently being visited
    counter: StateReadCounter<'a>,
    /// Names of deserializer functions to remove `parent` param from.
    /// `None` if `PARENT` flag is set, so `parent` params are kept.
    parent_fn_names: Option<&'p FxHashSet<String>>,
}

impl<'a, 'p> PostProcess<'a, 'p> {
    pub fn transform(
        program: &mut Program<'a>,
        parent_fn_names: Option<&'p FxHashSet<String>>,
        allocator: &'a Allocator,
    ) {
        let mut post_process = Self {
            ast: DummyAstBuilder::new(allocator),
            counter: StateReadCounter::default(),
            parent_fn_names,
        };
        post_process.visit_program(program);
    }
}

impl<'a> VisitMut<'a> for PostProcess<'a, '_> {
    fn visit_statements(&mut self, stmts: &mut ArenaVec<'a, Statement<'a>>) {
        // Remove `INLINING_BARRIER();` statements, and visit all other statements.
        // If the statements either side of a barrier are both `var` declarations, merge them
        // into one, as the minifier would have done if the barrier wasn't there.
        let mut index = 0;
        while index < stmts.len() {
            let stmt = &mut stmts[index];
            if !Self::is_inlining_barrier(stmt) {
                self.visit_statement(stmt);
                index += 1;
                continue;
            }

            // Barriers are rare, so just shuffle up the statements after it
            stmts.remove(index);

            if index > 0
                && let Some(
                    [
                        Statement::VariableDeclaration(prev_decl),
                        Statement::VariableDeclaration(next_decl),
                    ],
                ) = stmts.get_mut(index - 1..=index)
                && prev_decl.kind == VariableDeclarationKind::Var
                && next_decl.kind == VariableDeclarationKind::Var
            {
                // Visit the declaration after the barrier before merging it into the one before
                // the barrier, which has already been visited
                self.visit_variable_declaration(next_decl);
                prev_decl.declarations.append(&mut next_decl.declarations);
                stmts.remove(index);
            }
        }
    }

    fn visit_function(&mut self, func: &mut Function<'a>, flags: ScopeFlags) {
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_function(self, func, flags);
        let counter = mem::replace(&mut self.counter, parent_counter);

        let locals = counter.locals();
        if !locals.is_empty() {
            let body = func.body.as_mut().unwrap();
            StateReadReplacer { ast: &self.ast, locals: &locals }.visit_function_body(body);
            self.insert_declaration(&mut body.statements, &locals);
        }

        self.counter.merge_nested(counter);
    }

    fn visit_arrow_function_expression(&mut self, func: &mut ArrowFunctionExpression<'a>) {
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_arrow_function_expression(self, func);
        let counter = mem::replace(&mut self.counter, parent_counter);

        let locals = counter.locals();
        if !locals.is_empty() {
            StateReadReplacer { ast: &self.ast, locals: &locals }
                .visit_arrow_function_body(&mut func.body);
            if let ArrowFunctionBody::FunctionBody(body) = &mut func.body {
                self.insert_declaration(&mut body.statements, &locals);
            } else {
                // Convert expression body to block body, to make room for declaration.
                // `() => expr` -> `() => { var { int32 } = STATE; return expr; }`.
                let decl = self.create_declaration(&locals);
                func.body.replace_with(|body| {
                    let ret = Statement::new_return_statement(
                        SPAN,
                        Some(body.into_expression()),
                        &self.ast,
                    );
                    ArrowFunctionBody::new_function_body(
                        SPAN,
                        [],
                        ArenaVec::from_array_in([decl, ret], &self.ast),
                        &self.ast,
                    )
                });
            }
        }

        self.counter.merge_nested(counter);
    }

    fn visit_class(&mut self, class: &mut Class<'a>) {
        // Class field initializers and static blocks are evaluated in their own function scopes.
        // Don't count reads in them, and don't move them into locals.
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_class(self, class);
        let counter = mem::replace(&mut self.counter, parent_counter);
        self.counter.merge_nested(counter);
    }

    fn visit_formal_parameters(&mut self, params: &mut FormalParameters<'a>) {
        self.counter.in_params = true;
        walk_mut::walk_formal_parameters(self, params);
        self.counter.in_params = false;
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Some(prop) = state_prop_read(expr) {
            self.counter.add_read(prop);
        } else if is_pos_shift(expr) {
            self.counter.add_pos_shift();
        } else {
            walk_mut::walk_expression(self, expr);
        }
    }

    fn visit_simple_assignment_target(&mut self, target: &mut SimpleAssignmentTarget<'a>) {
        let object = match target {
            SimpleAssignmentTarget::StaticMemberExpression(member) => Some(&member.object),
            SimpleAssignmentTarget::ComputedMemberExpression(member) => Some(&member.object),
            SimpleAssignmentTarget::PrivateFieldExpression(member) => Some(&member.object),
            _ => None,
        };
        if object.is_some_and(is_state) {
            self.counter.has_write = true;
        }

        if let SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) = target
            && ident.name == POS
        {
            self.counter.pos_write = true;
        }

        walk_mut::walk_simple_assignment_target(self, target);
    }

    fn visit_variable_declarator(&mut self, declarator: &mut VariableDeclarator<'a>) {
        // Remove `parent` param from deserializer functions which take one
        if let Some(parent_fn_names) = self.parent_fn_names
            && let BindingPattern::BindingIdentifier(ident) = &declarator.id
            && parent_fn_names.contains(ident.name.as_str())
            && let Some(Expression::ArrowFunctionExpression(func)) = &mut declarator.init
        {
            func.params.items.remove(PARENT_PARAM_INDEX);
        }

        walk_mut::walk_variable_declarator(self, declarator);
    }

    fn visit_call_expression(&mut self, call: &mut CallExpression<'a>) {
        // Remove `parent` argument from calls to deserializer functions which take a `parent` param
        if let Some(parent_fn_names) = self.parent_fn_names
            && let Expression::Identifier(callee) = &call.callee
            && parent_fn_names.contains(callee.name.as_str())
        {
            call.arguments.remove(PARENT_PARAM_INDEX);
        }

        walk_mut::walk_call_expression(self, call);
    }

    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        assert!(
            ident.name != INLINING_BARRIER,
            "`INLINING_BARRIER` must only be used in `INLINING_BARRIER();` statements"
        );
        // After `parent` params are removed, there's no `parent` variable
        assert!(
            self.parent_fn_names.is_none() || ident.name != PARENT,
            "`parent` is referenced in a variant where `PARENT` flag is not set"
        );
        self.counter.names.insert(ident.name);
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        // Declaring a `pos` var in function body shadows the `pos` param, so treat as a write to it
        if ident.name == POS && !self.counter.in_params {
            self.counter.pos_write = true;
        }
        self.counter.names.insert(ident.name);
    }
}

impl<'a> PostProcess<'a, '_> {
    /// Check if `stmt` is `INLINING_BARRIER();`.
    fn is_inlining_barrier(stmt: &Statement<'_>) -> bool {
        if let Statement::ExpressionStatement(expr_stmt) = stmt
            && let Expression::CallExpression(call) = &expr_stmt.expression
            && let Expression::Identifier(callee) = &call.callee
            && callee.name == INLINING_BARRIER
        {
            assert!(call.arguments.is_empty(), "`INLINING_BARRIER()` takes no arguments");
            true
        } else {
            false
        }
    }

    /// Insert declaration of `locals` at start of a function body's statements.
    ///
    /// If first statement is a `var` declaration, add to start of it
    /// (`var { int32 } = STATE, pos32 = pos >> 2, node = ...`).
    /// Otherwise, insert a `var` declaration (`var { int32 } = STATE, pos32 = pos >> 2;`).
    fn insert_declaration(
        &self,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        locals: &Locals<'a>,
    ) {
        if let Some(Statement::VariableDeclaration(decl)) = statements.first_mut()
            && decl.kind == VariableDeclarationKind::Var
        {
            for (index, declarator) in self.create_declarators(locals).into_iter().enumerate() {
                decl.declarations.insert(index, declarator);
            }
        } else {
            statements.insert(0, self.create_declaration(locals));
        }
    }

    /// Create `var` declaration of `locals`
    /// (`var { int32, uint8 } = STATE, pos32 = pos >> 2;`).
    ///
    /// `var`, not `let`, like all variables in functions. See [`generate_deserializers`].
    ///
    /// [`generate_deserializers`]: super::generate_deserializers
    fn create_declaration(&self, locals: &Locals<'a>) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            self.create_declarators(locals),
            false,
            &self.ast,
        )
    }

    /// Create declarators of `locals` (`{ int32, uint8 } = STATE` and `pos32 = pos >> 2`).
    fn create_declarators(&self, locals: &Locals<'a>) -> ArenaVec<'a, VariableDeclarator<'a>> {
        let mut declarators = ArenaVec::new_in(&self.ast);
        if !locals.props.is_empty() {
            declarators.push(self.create_state_declarator(&locals.props));
        }
        if locals.pos32 {
            declarators.push(self.create_pos32_declarator());
        }
        declarators
    }

    /// Create declarator of locals for `STATE` properties `props` (`{ int32, uint8 } = STATE`).
    fn create_state_declarator(&self, props: &[Ident<'a>]) -> VariableDeclarator<'a> {
        let properties = ArenaVec::from_iter_in(
            props.iter().map(|&prop| {
                BindingProperty::new(
                    SPAN,
                    PropertyKey::new_static_identifier(SPAN, prop, &self.ast),
                    BindingPattern::new_binding_identifier(SPAN, prop, &self.ast),
                    true,
                    &self.ast,
                )
            }),
            &self.ast,
        );
        VariableDeclarator::new(
            SPAN,
            BindingPattern::new_object_pattern(SPAN, properties, None, &self.ast),
            None,
            Some(Expression::new_identifier(SPAN, STATE, &self.ast)),
            false,
            &self.ast,
        )
    }

    /// Create declarator of `pos32` local (`pos32 = pos >> 2`).
    fn create_pos32_declarator(&self) -> VariableDeclarator<'a> {
        let init = Expression::new_binary_expression(
            SPAN,
            Expression::new_identifier(SPAN, POS, &self.ast),
            BinaryOperator::ShiftRight,
            Expression::new_numeric_literal(SPAN, 2.0, None, &self.ast),
            &self.ast,
        );
        VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, POS32, &self.ast),
            None,
            Some(init),
            false,
            &self.ast,
        )
    }
}

/// Locals to add to a function, for [`PostProcess`].
struct Locals<'a> {
    /// `STATE` properties to move into locals
    props: Vec<Ident<'a>>,
    /// `true` if `pos >> 2` should be moved into a `pos32` local
    pos32: bool,
}

impl Locals<'_> {
    /// Returns `true` if there are no locals to add.
    fn is_empty(&self) -> bool {
        self.props.is_empty() && !self.pos32
    }
}

/// Reads of `STATE` properties and `pos >> 2` expressions in a function, for [`PostProcess`].
#[derive(Default)]
struct StateReadCounter<'a> {
    /// `STATE` properties read in the function body, with number of reads, in order of first read.
    /// Does not include reads in nested functions or in params.
    reads: Vec<(Ident<'a>, u32)>,
    /// `true` if function, or a nested function, writes to `STATE`
    has_write: bool,
    /// Number of `pos >> 2` expressions in the function body.
    /// Does not include those in nested functions or in params.
    pos_shift_count: u32,
    /// `true` if function, or a nested function, writes to `pos` (or declares a `pos` var)
    pos_write: bool,
    /// Names of all bindings and references in the function, including in nested functions
    names: IdentHashSet<'a>,
    /// `true` while visiting the function's params
    in_params: bool,
}

impl<'a> StateReadCounter<'a> {
    /// Record a read of `STATE` property `prop`.
    fn add_read(&mut self, prop: Ident<'a>) {
        if self.in_params {
            return;
        }
        if let Some(entry) = self.reads.iter_mut().find(|(p, _)| *p == prop) {
            entry.1 += 1;
        } else {
            self.reads.push((prop, 1));
        }
    }

    /// Record a `pos >> 2` expression.
    fn add_pos_shift(&mut self) {
        if !self.in_params {
            self.pos_shift_count += 1;
        }
    }

    /// Get locals to add to the function.
    ///
    /// * `STATE` properties which are read more than once, and whose names don't clash with
    ///   an existing binding or reference. None if function writes to `STATE`.
    /// * `pos32`, if `pos >> 2` occurs more than once, function doesn't write to `pos`,
    ///   and `pos32` doesn't clash with an existing binding or reference.
    fn locals(&self) -> Locals<'a> {
        let props = if self.has_write {
            vec![]
        } else {
            self.reads
                .iter()
                .filter(|&&(prop, count)| count > 1 && !self.names.contains(&prop))
                .map(|&(prop, _)| prop)
                .collect()
        };
        let pos32 = self.pos_shift_count > 1 && !self.pos_write && !self.names.contains(&POS32);
        Locals { props, pos32 }
    }

    /// Add info from a nested function or class, which is relevant to the enclosing function.
    ///
    /// Reads are not added, as nested function's reads don't use enclosing function's locals.
    fn merge_nested(&mut self, nested: Self) {
        self.has_write |= nested.has_write;
        self.pos_write |= nested.pos_write;
        self.names.extend(nested.names);
    }
}

/// Visitor which replaces reads of `STATE` properties and `pos >> 2` expressions with references
/// to locals, for [`PostProcess`].
///
/// Does not enter nested functions or classes.
struct StateReadReplacer<'a, 'r> {
    ast: &'r DummyAstBuilder<'a>,
    /// Locals to replace with
    locals: &'r Locals<'a>,
}

impl<'a> VisitMut<'a> for StateReadReplacer<'a, '_> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Some(prop) = state_prop_read(expr)
            && self.locals.props.contains(&prop)
        {
            *expr = Expression::new_identifier(SPAN, prop, self.ast);
            return;
        }
        if self.locals.pos32 && is_pos_shift(expr) {
            *expr = Expression::new_identifier(SPAN, POS32, self.ast);
            return;
        }

        walk_mut::walk_expression(self, expr);
    }

    fn visit_function(&mut self, _func: &mut Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _func: &mut ArrowFunctionExpression<'a>) {}

    fn visit_class(&mut self, _class: &mut Class<'a>) {}
}

/// If `expr` is a read of a `STATE` property (`STATE.int32`), get name of the property.
fn state_prop_read<'a>(expr: &Expression<'a>) -> Option<Ident<'a>> {
    if let Expression::StaticMemberExpression(member) = expr
        && !member.optional
        && is_state(&member.object)
    {
        Some(member.property.name)
    } else {
        None
    }
}

/// Check if `expr` is a reference to `STATE`.
fn is_state(expr: &Expression<'_>) -> bool {
    matches!(expr, Expression::Identifier(ident) if ident.name == STATE)
}

/// Check if `expr` is `pos >> 2`.
fn is_pos_shift(expr: &Expression<'_>) -> bool {
    if let Expression::BinaryExpression(binary) = expr
        && binary.operator == BinaryOperator::ShiftRight
        && let Expression::Identifier(left) = &binary.left
        && left.name == POS
        && let Expression::NumericLiteral(right) = &binary.right
    {
        right.value.to_bits() == 2.0f64.to_bits()
    } else {
        false
    }
}
