use oxc_allocator::{ArenaBox, ArenaVec, CloneIn, GetAllocator, ReplaceWith};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, SPAN};
use oxc_str::{Ident, Str};
use oxc_syntax::node::NodeId;

use crate::{IsolatedDeclarations, diagnostics::default_export_inferred};

impl<'a> IsolatedDeclarations<'a> {
    pub(crate) fn transform_export_all_declaration(
        &self,
        prev_decl: &ExportAllDeclaration<'a>,
    ) -> ArenaBox<'a, ExportAllDeclaration<'a>> {
        let declaration = ExportAllDeclaration::boxed(
            prev_decl.span,
            prev_decl.exported.clone_in_with_semantic_ids(self.allocator()),
            prev_decl.source.clone_in_with_semantic_ids(self.allocator()),
            None,
            prev_decl.export_kind,
            self,
        );
        declaration.set_node_id(prev_decl.node_id());
        declaration
    }

    pub(crate) fn transform_export_from_declaration(
        &self,
        prev_decl: &ExportFromDeclaration<'a>,
    ) -> ArenaBox<'a, ExportFromDeclaration<'a>> {
        let declaration = ExportFromDeclaration::boxed(
            prev_decl.span,
            prev_decl.specifiers.clone_in_with_semantic_ids(self.allocator()),
            prev_decl.source.clone_in_with_semantic_ids(self.allocator()),
            prev_decl.export_kind,
            None,
            self,
        );
        declaration.set_node_id(prev_decl.node_id());
        declaration
    }

    pub(crate) fn transform_export_declaration(
        &mut self,
        prev_decl: &ExportDeclaration<'a>,
    ) -> Option<ArenaBox<'a, ExportDeclaration<'a>>> {
        let decl = self.transform_declaration(&prev_decl.declaration, false)?;
        let export = ExportDeclaration::boxed(prev_decl.span, decl, self);
        export.set_node_id(prev_decl.node_id());
        Some(export)
    }

    pub(crate) fn create_unique_name(&self, name: &str) -> Str<'a> {
        let mut binding = Ident::from_str_in(name, self);
        let mut i = 1;
        while self.scope.has_reference(binding) {
            binding = Ident::from_str_in(format!("{name}_{i}").as_str(), self);
            i += 1;
        }
        binding.into()
    }

    pub(crate) fn transform_export_default_declaration(
        &self,
        decl: &ExportDefaultDeclaration<'a>,
    ) -> Option<(Option<Statement<'a>>, Statement<'a>)> {
        let declaration = match &decl.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(decl) => Some((
                None,
                ExportDefaultDeclarationKind::FunctionDeclaration(
                    self.transform_function(decl, Some(false)),
                ),
            )),
            ExportDefaultDeclarationKind::ClassDeclaration(decl) => Some((
                None,
                ExportDefaultDeclarationKind::ClassDeclaration(
                    self.transform_class(decl, Some(false)),
                ),
            )),
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {
                Some((None, decl.declaration.clone_in_with_semantic_ids(self.allocator())))
            }
            declaration @ match_expression!(ExportDefaultDeclarationKind) => self
                .transform_export_expression(decl.span, decl.node_id(), declaration.to_expression())
                .map(|(var_decl, expr)| (var_decl, ExportDefaultDeclarationKind::from(expr))),
        };

        declaration.map(|(var_decl, declaration)| {
            // When `var_decl` is Some, the comments are moved to the variable declaration, otherwise
            // keep the comments on the export default declaration to avoid losing them.
            // ```ts
            // // comment
            // export default function(): void {}
            //
            // // comment
            // export default 1;
            // ```
            //
            // to
            //
            // ```ts
            // // comment
            // export default function(): void;
            //
            // // comment
            // const _default = 1;
            // export default _default;
            // ```

            let declaration = if var_decl.is_some() {
                Statement::new_export_default_declaration(SPAN, declaration, self)
            } else {
                let export =
                    Statement::new_export_default_declaration(decl.span, declaration, self);
                export.set_node_id(decl.node_id());
                export
            };
            (var_decl, declaration)
        })
    }

    fn transform_export_expression(
        &self,
        decl_span: Span,
        decl_id: NodeId,
        expr: &Expression<'a>,
    ) -> Option<(Option<Statement<'a>>, Expression<'a>)> {
        if matches!(expr, Expression::Identifier(_)) {
            None
        } else {
            // declare const _default: Type
            let kind = VariableDeclarationKind::Const;
            let name = self.create_unique_name("_default");
            let id = BindingPattern::new_binding_identifier(SPAN, name, self);
            let type_annotation = self
                .infer_type_from_expression(expr)
                .map(|ts_type| TSTypeAnnotation::boxed(SPAN, ts_type, self));

            if type_annotation.is_none() {
                self.error(default_export_inferred(expr.span()));
            }

            let declaration = VariableDeclarator::new(SPAN, id, type_annotation, None, false, self);

            let variable_statement = Statement::new_variable_declaration(
                decl_span,
                kind,
                [declaration],
                self.is_declare(),
                self,
            );
            variable_statement.set_node_id(decl_id);
            Some((Some(variable_statement), Expression::new_identifier(SPAN, name, self)))
        }
    }

    pub(crate) fn transform_ts_export_assignment(
        &self,
        decl: &TSExportAssignment<'a>,
    ) -> Option<(Option<Statement<'a>>, Statement<'a>)> {
        self.transform_export_expression(decl.span, decl.node_id(), &decl.expression).map(
            |(var_decl, expr)| (var_decl, Statement::new_ts_export_assignment(SPAN, expr, self)),
        )
    }

    pub(crate) fn transform_import_declaration(
        &self,
        decl: &ImportDeclaration<'a>,
    ) -> Option<ArenaBox<'a, ImportDeclaration<'a>>> {
        let specifiers = decl.specifiers.as_ref()?;

        let mut new_specifiers = ArenaVec::with_capacity_in(specifiers.len(), self);
        specifiers.iter().for_each(|specifier| {
            let is_referenced = self.scope.has_reference(specifier.name());
            if is_referenced {
                new_specifiers.push(specifier.clone_in_with_semantic_ids(self.allocator()));
            }
        });

        if new_specifiers.is_empty() {
            // We don't need to print this import statement
            None
        } else {
            let import = ImportDeclaration::boxed(
                decl.span,
                Some(new_specifiers),
                decl.source.clone(),
                None,
                decl.with_clause.clone_in_with_semantic_ids(self.allocator()),
                decl.import_kind,
                self,
            );
            import.set_node_id(decl.node_id());
            Some(import)
        }
    }

    /// Strip export keyword from ExportDeclaration
    ///
    /// ```ts
    /// export const a = 1;
    /// export function b() {}
    /// ```
    /// to
    /// ```ts
    /// const a = 1;
    /// function b() {}
    /// ```
    pub(crate) fn strip_export_keyword(&self, stmts: &mut ArenaVec<'a, Statement<'a>>) {
        stmts.iter_mut().for_each(|stmt| {
            if let Statement::ExportDeclaration(_) = stmt {
                stmt.replace_with(|stmt| {
                    let Statement::ExportDeclaration(decl) = stmt else { unreachable!() };
                    self.extra_jsdoc_owners
                        .borrow_mut()
                        .insert(decl.node_id(), decl.declaration.node_id());
                    Statement::from(decl.unbox().declaration)
                });
            }
        });
    }
}
