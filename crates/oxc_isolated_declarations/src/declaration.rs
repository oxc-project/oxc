use std::cell::Cell;

use oxc_allocator::{ArenaBox, ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, VisitMut, walk_mut::walk_ts_signatures};
use oxc_ecmascript::BoundNames;
use oxc_span::{GetSpan, SPAN};
use oxc_syntax::scope::ScopeFlags;

use crate::{
    IsolatedDeclarations,
    diagnostics::{
        accessor_must_have_explicit_return_type, binding_element_export,
        inferred_type_of_expression, signature_computed_property_name,
        variable_must_have_explicit_type,
    },
};

impl<'a> IsolatedDeclarations<'a> {
    pub(crate) fn transform_variable_declaration(
        &self,
        decl: &VariableDeclaration<'a>,
        check_binding: bool,
    ) -> Option<ArenaBox<'a, VariableDeclaration<'a>>> {
        if decl.declare {
            (!self.is_declare()).then(|| {
                let declarations = decl.declarations.clone_in_with_semantic_ids(self.allocator());
                self.transform_variable_declaration_with_new_declarations(decl, declarations)
            })
        } else {
            let declarations = ArenaVec::from_iter_in(
                decl.declarations.iter().filter_map(|declarator| {
                    self.transform_variable_declarator(declarator, decl.kind, check_binding)
                }),
                self,
            );
            Some(self.transform_variable_declaration_with_new_declarations(decl, declarations))
        }
    }

    pub(crate) fn transform_variable_declaration_with_new_declarations(
        &self,
        decl: &VariableDeclaration<'a>,
        declarations: ArenaVec<'a, VariableDeclarator<'a>>,
    ) -> ArenaBox<'a, VariableDeclaration<'a>> {
        let declaration =
            VariableDeclaration::boxed(decl.span, decl.kind, declarations, self.is_declare(), self);
        declaration.set_node_id(decl.node_id());
        declaration
    }

    pub(crate) fn transform_variable_declarator(
        &self,
        decl: &VariableDeclarator<'a>,
        kind: VariableDeclarationKind,
        check_binding: bool,
    ) -> Option<VariableDeclarator<'a>> {
        if decl.id.is_destructuring_pattern() {
            decl.id.bound_names(&mut |id| {
                if !check_binding || self.scope.has_value_reference(id.name) {
                    self.error(binding_element_export(id.span));
                }
            });
            return None;
        }

        if check_binding
            && let Some(name) = decl.id.get_identifier_name()
            && !self.scope.has_value_reference(name)
        {
            return None;
        }

        let mut binding_type = None;
        let mut init = None;
        if decl.type_annotation.is_none() {
            if let Some(init_expr) = &decl.init {
                if kind.is_const() {
                    init = self.get_literal_initializer_without_const_assertion(init_expr);
                }
                if init.is_none()
                    && (!kind.is_const() || !matches!(init_expr, Expression::TemplateLiteral(_)))
                {
                    binding_type = self.infer_type_from_expression(init_expr);
                }
            }
            if init.is_none() && binding_type.is_none() {
                binding_type = Some(TSType::new_ts_unknown_keyword(SPAN, self));
                if !decl.init.as_ref().is_some_and(Expression::is_function) {
                    self.error(variable_must_have_explicit_type(decl.id.span()));
                }
            }
        }
        let id = decl.id.clone_in_with_semantic_ids(self.allocator());

        let type_annotation = if let Some(annotation) = &decl.type_annotation {
            Some(annotation.clone_in_with_semantic_ids(self.allocator()))
        } else {
            binding_type.map(|ts_type| TSTypeAnnotation::boxed(SPAN, ts_type, self))
        };

        let declarator =
            VariableDeclarator::new(decl.span, id, type_annotation, init, decl.definite, self);
        declarator.set_node_id(decl.node_id());
        Some(declarator)
    }

    fn transform_ts_module_block(
        &mut self,
        block: &ArenaBox<'a, TSModuleBlock<'a>>,
    ) -> ArenaBox<'a, TSModuleBlock<'a>> {
        // We need to enter a new scope for the module block, avoid add binding to the parent scope
        // TODO: doesn't have a scope_id!
        self.scope.enter_scope(ScopeFlags::TsModuleBlock, &Cell::default());
        let stmts = self.transform_statements_on_demand(&block.body);
        self.scope.leave_scope();
        let body = TSModuleBlock::boxed(SPAN, [], stmts, self);
        body.set_node_id(block.node_id());
        body
    }

    pub(crate) fn transform_ts_external_module_declaration(
        &mut self,
        decl: &ArenaBox<'a, TSExternalModuleDeclaration<'a>>,
    ) -> ArenaBox<'a, TSExternalModuleDeclaration<'a>> {
        if decl.declare {
            return decl.clone_in_with_semantic_ids(self.allocator());
        }

        let body = decl.body.as_ref().map(|block| self.transform_ts_module_block(block));
        let module = TSExternalModuleDeclaration::boxed(
            decl.span,
            decl.id.clone_in_with_semantic_ids(self.allocator()),
            decl.attributes.clone_in_with_semantic_ids(self.allocator()),
            body,
            self.is_declare(),
            self,
        );
        module.set_node_id(decl.node_id());
        module
    }

    pub(crate) fn transform_ts_namespace_declaration(
        &mut self,
        decl: &ArenaBox<'a, TSNamespaceDeclaration<'a>>,
    ) -> ArenaBox<'a, TSNamespaceDeclaration<'a>> {
        if decl.declare {
            let mut decl = decl.clone_in_with_semantic_ids(self.allocator());
            decl.declare = self.is_declare();
            return decl;
        }

        // Follows https://github.com/microsoft/TypeScript/pull/54134
        let kind = TSNamespaceDeclarationKind::Namespace;
        match &decl.body {
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner_decl) => {
                let inner = self.transform_ts_namespace_declaration(inner_decl);
                let namespace = TSNamespaceDeclaration::boxed(
                    decl.span,
                    decl.id.clone_in_with_semantic_ids(self.allocator()),
                    TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner),
                    kind,
                    self.is_declare(),
                    self,
                );
                namespace.set_node_id(decl.node_id());
                namespace
            }
            TSNamespaceDeclarationBody::TSModuleBlock(block) => {
                let body = self.transform_ts_module_block(block);
                let namespace = TSNamespaceDeclaration::boxed(
                    decl.span,
                    decl.id.clone_in_with_semantic_ids(self.allocator()),
                    TSNamespaceDeclarationBody::TSModuleBlock(body),
                    kind,
                    self.is_declare(),
                    self,
                );
                namespace.set_node_id(decl.node_id());
                namespace
            }
        }
    }

    pub(crate) fn transform_declaration(
        &mut self,
        decl: &Declaration<'a>,
        check_binding: bool,
    ) -> Option<Declaration<'a>> {
        match decl {
            Declaration::FunctionDeclaration(func) => {
                let needs_transform = !check_binding
                    || func.id.as_ref().is_some_and(|id| self.scope.has_value_reference(id.name));
                needs_transform
                    .then(|| Declaration::FunctionDeclaration(self.transform_function(func, None)))
            }
            Declaration::VariableDeclaration(decl) => self
                .transform_variable_declaration(decl, check_binding)
                .map(Declaration::VariableDeclaration),
            Declaration::ClassDeclaration(decl) => {
                let needs_transform = !check_binding
                    || decl.id.as_ref().is_some_and(|id| self.scope.has_reference(id.name));
                needs_transform
                    .then(|| Declaration::ClassDeclaration(self.transform_class(decl, None)))
            }
            Declaration::TSTypeAliasDeclaration(alias_decl) => {
                if !check_binding || self.scope.has_reference(alias_decl.id.name) {
                    let mut alias_decl = alias_decl.clone_in_with_semantic_ids(self.allocator());
                    alias_decl.declare &= self.is_declare();
                    let mut decl = Declaration::TSTypeAliasDeclaration(alias_decl);
                    self.visit_declaration(&mut decl);
                    Some(decl)
                } else {
                    None
                }
            }
            Declaration::TSInterfaceDeclaration(interface_decl) => {
                if !check_binding || self.scope.has_reference(interface_decl.id.name) {
                    let mut interface_decl =
                        interface_decl.clone_in_with_semantic_ids(self.allocator());
                    interface_decl.declare &= self.is_declare();
                    let mut decl = Declaration::TSInterfaceDeclaration(interface_decl);
                    self.visit_declaration(&mut decl);
                    Some(decl)
                } else {
                    None
                }
            }
            Declaration::TSEnumDeclaration(enum_decl) => {
                if !check_binding || self.scope.has_reference(enum_decl.id.name) {
                    Some(self.transform_ts_enum_declaration(enum_decl))
                } else {
                    None
                }
            }
            Declaration::TSExternalModuleDeclaration(decl) => {
                if check_binding {
                    None
                } else {
                    Some(Declaration::TSExternalModuleDeclaration(
                        self.transform_ts_external_module_declaration(decl),
                    ))
                }
            }
            Declaration::TSNamespaceDeclaration(decl) => {
                if !check_binding || self.scope.has_reference(decl.id.name) {
                    Some(Declaration::TSNamespaceDeclaration(
                        self.transform_ts_namespace_declaration(decl),
                    ))
                } else {
                    None
                }
            }
            Declaration::TSGlobalDeclaration(decl) => Some(Declaration::TSGlobalDeclaration(
                decl.clone_in_with_semantic_ids(self.allocator()),
            )),
            Declaration::TSImportEqualsDeclaration(decl) => {
                if !check_binding || self.scope.has_reference(decl.id.name) {
                    Some(Declaration::TSImportEqualsDeclaration(
                        decl.clone_in_with_semantic_ids(self.allocator()),
                    ))
                } else {
                    None
                }
            }
        }
    }

    fn report_signature_property_key(&self, key: &PropertyKey<'a>) {
        if !key.is_computed() {
            return;
        }

        let is_not_allowed = match key {
            PropertyKey::Identifier(_) => false,
            PropertyKey::StaticMemberExpression(expr) => {
                !expr.get_first_object().is_identifier_reference()
            }
            key => !Self::is_literal_key(key),
        };

        if is_not_allowed {
            self.error(signature_computed_property_name(key.span()));
        }
    }
}

impl<'a> VisitMut<'a> for IsolatedDeclarations<'a> {
    fn visit_ts_signatures(&mut self, signatures: &mut ArenaVec<'a, TSSignature<'a>>) {
        self.transform_ts_signatures(signatures);
        walk_ts_signatures(self, signatures);
    }

    fn visit_ts_method_signature(&mut self, signature: &mut TSMethodSignature<'a>) {
        self.report_signature_property_key(&signature.key);
        if signature.return_type.is_none() {
            match signature.kind {
                TSMethodSignatureKind::Method => {
                    self.error(inferred_type_of_expression(signature.span));
                }
                TSMethodSignatureKind::Get => {
                    self.error(accessor_must_have_explicit_return_type(signature.key.span()));
                }
                TSMethodSignatureKind::Set => {
                    // setter method don't need return type
                }
            }
        }
    }

    fn visit_ts_property_signature(&mut self, signature: &mut TSPropertySignature<'a>) {
        self.report_signature_property_key(&signature.key);
    }
}
