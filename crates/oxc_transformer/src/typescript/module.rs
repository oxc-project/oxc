use oxc_allocator::{ArenaBox, ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_semantic::SymbolFlags;
use oxc_span::SPAN;
use oxc_str::static_ident;
use oxc_syntax::reference::ReferenceFlags;
use oxc_traverse::Traverse;

use super::{EraseReferences, annotations::TypeScriptAnnotations, diagnostics};

use crate::{Module, context::TraverseCtx, state::TransformState};

pub struct TypeScriptModule {
    /// <https://babeljs.io/docs/babel-plugin-transform-typescript#onlyremovetypeimports>
    only_remove_type_imports: bool,
    module: Module,
    pending_import_equals: usize,
}

impl TypeScriptModule {
    pub fn new(only_remove_type_imports: bool, module: Module) -> Self {
        Self { only_remove_type_imports, module, pending_import_equals: 0 }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for TypeScriptModule {
    fn exit_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        // In Babel, it will insert `use strict` in `@babel/transform-modules-commonjs` plugin.
        // Once we have a commonjs plugin, we can consider moving this logic there.
        if self.module.is_commonjs() {
            let has_use_strict = program.directives.iter().any(Directive::is_use_strict);
            if !has_use_strict {
                program.directives.insert(0, Directive::new_use_strict(ctx));
            }
        }
    }

    fn enter_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::TSExportAssignment(export_assignment) = stmt else { return };
        if let Expression::Identifier(ident) = &export_assignment.expression {
            let scoping = ctx.scoping_mut();
            let id = ident.reference_id();
            // Namespace lowering can turn a value alias into a type import after resolution.
            if let Some(symbol_id) = scoping.get_reference(id).symbol_id()
                && !scoping.symbol_flags(symbol_id).is_value()
            {
                *scoping.get_reference_mut(id).flags_mut() = ReferenceFlags::Type;
                return;
            }
            // Unresolved identifiers initially allow both type and value references.
            *scoping.get_reference_mut(id).flags_mut() = ReferenceFlags::Read;
        }
        *stmt = self.transform_ts_export_assignment(export_assignment, ctx);
    }

    fn enter_declaration(&mut self, decl: &mut Declaration<'a>, ctx: &mut TraverseCtx<'a>) {
        let Declaration::TSImportEqualsDeclaration(import) = decl else { return };
        if import.import_kind.is_type() {
            return;
        }
        if self.only_remove_type_imports || ctx.parent().is_export_declaration() {
            *decl = self.transform_ts_import_equals(import, ctx);
        } else {
            // Decorator metadata can introduce the first runtime read later in the list.
            self.pending_import_equals += 1;
        }
    }
}

impl<'a> TypeScriptModule {
    pub fn finish_import_equals(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        annotations: &TypeScriptAnnotations<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.pending_import_equals == 0 {
            return;
        }

        // Resolve chains backwards: dropping `import B = A.B` can make A unused too.
        let mut removed = false;
        for stmt in stmts.iter_mut().rev() {
            let Statement::TSImportEqualsDeclaration(import) = stmt else { continue };
            self.pending_import_equals -= 1;
            if annotations.has_value_reference(&import.id, ctx) {
                *stmt = Statement::from(self.transform_ts_import_equals(import, ctx));
            } else {
                EraseReferences(ctx.scoping_mut())
                    .visit_ts_module_reference(&import.module_reference);
                TypeScriptAnnotations::remove_binding(&import.id, ctx);
                removed = true;
            }
        }
        if removed {
            stmts.retain(|stmt| !matches!(stmt, Statement::TSImportEqualsDeclaration(_)));
        }
    }

    /// Transform `export = expression` to `module.exports = expression`.
    fn transform_ts_export_assignment(
        &self,
        export_assignment: &mut TSExportAssignment<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        if self.module.is_esm() {
            ctx.state.error(diagnostics::export_assignment_cannot_bed_used_in_esm(
                export_assignment.span,
            ));
        }

        // module.exports
        let module_exports = {
            let module = static_ident!("module");
            let reference_id = ctx.create_reference_in_current_scope(module, ReferenceFlags::Read);
            let reference =
                IdentifierReference::boxed_with_reference_id(SPAN, module, reference_id, ctx);
            let object = Expression::Identifier(reference);
            let property = IdentifierName::new(SPAN, "exports", ctx);
            MemberExpression::new_static_member_expression(SPAN, object, property, false, ctx)
        };

        let left = AssignmentTarget::from(SimpleAssignmentTarget::from(module_exports));
        let right = export_assignment.expression.take_in(ctx);
        let assignment_expr = Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            left,
            right,
            ctx,
        );
        Statement::new_expression_statement(SPAN, assignment_expr, ctx)
    }

    /// Transform TSImportEqualsDeclaration to a VariableDeclaration.
    ///
    /// ```TypeScript
    /// import module = require('module');
    /// import AliasModule = LongNameModule;
    ///
    /// ```JavaScript
    /// const module = require('module');
    /// const AliasModule = LongNameModule;
    /// ```
    fn transform_ts_import_equals(
        &self,
        decl: &mut TSImportEqualsDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Declaration<'a> {
        let binding = BindingPattern::BindingIdentifier(ArenaBox::new_in(decl.id.clone(), ctx));
        let decl_span = decl.span;

        let flags = ctx.scoping_mut().symbol_flags_mut(decl.id.symbol_id());
        flags.remove(SymbolFlags::Import);

        let (kind, init) = match &mut decl.module_reference {
            TSModuleReference::IdentifierReference(ident) => {
                flags.insert(SymbolFlags::FunctionScopedVariable);

                let reference_id = ident.reference_id();
                let reference = ctx.scoping_mut().get_reference_mut(reference_id);
                *reference.flags_mut() = ReferenceFlags::Read;

                let ident = Expression::new_identifier_with_reference_id(
                    ident.span,
                    ident.name,
                    reference_id,
                    ctx,
                );
                (VariableDeclarationKind::Var, ident)
            }
            TSModuleReference::QualifiedName(qualified_name) => {
                flags.insert(SymbolFlags::FunctionScopedVariable);

                let init = MemberExpression::new_static_member_expression(
                    SPAN,
                    self.transform_ts_type_name(&mut qualified_name.left, ctx),
                    qualified_name.right.clone(),
                    false,
                    ctx,
                )
                .into();
                (VariableDeclarationKind::Var, init)
            }
            TSModuleReference::ExternalModuleReference(reference) => {
                flags.insert(SymbolFlags::BlockScopedVariable | SymbolFlags::ConstVariable);

                if self.module.is_esm() {
                    ctx.state.error(diagnostics::import_equals_cannot_be_used_in_esm(decl_span));
                }

                let require = static_ident!("require");
                let require_symbol_id = ctx.scoping().find_binding(ctx.current_scope_id(), require);
                let callee =
                    ctx.create_ident_expr(SPAN, require, require_symbol_id, ReferenceFlags::Read);
                let str_lit = &reference.expression;
                let str_lit = StringLiteral::boxed(str_lit.span, str_lit.value, str_lit.raw, ctx);
                let argument = Argument::StringLiteral(str_lit);
                (
                    VariableDeclarationKind::Const,
                    Expression::new_call_expression(SPAN, callee, None, [argument], false, ctx),
                )
            }
        };
        let decl = VariableDeclarator::new(SPAN, binding, None, Some(init), false, ctx);

        Declaration::new_variable_declaration(SPAN, kind, [decl], false, ctx)
    }

    #[expect(clippy::self_only_used_in_recursion)]
    fn transform_ts_type_name(
        &self,
        type_name: &mut TSTypeName<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        match type_name {
            TSTypeName::IdentifierReference(ident) => {
                let reference_id = ident.reference_id();
                let reference = ctx.scoping_mut().get_reference_mut(reference_id);
                *reference.flags_mut() = ReferenceFlags::Read;
                Expression::new_identifier_with_reference_id(
                    ident.span,
                    ident.name,
                    reference_id,
                    ctx,
                )
            }
            TSTypeName::QualifiedName(qualified_name) => Expression::new_static_member_expression(
                SPAN,
                self.transform_ts_type_name(&mut qualified_name.left, ctx),
                qualified_name.right.clone(),
                false,
                ctx,
            ),
            TSTypeName::ThisExpression(e) => Expression::new_this_expression(e.span, ctx),
        }
    }
}
