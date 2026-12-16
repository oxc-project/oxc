use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_ecmascript::StringToNumber;
use oxc_span::{FileExtension, GetSpan, SPAN, Span};
use oxc_str::JSStr;
use oxc_syntax::number::ToJsString;

use crate::{
    Context, ParserConfig as Config, ParserImpl, StatementContext, diagnostics,
    js::{FunctionKind, VariableDeclarationParent},
    lexer::Kind,
    modifiers::{ModifierKind, ModifierKinds, Modifiers},
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum CallOrConstructorSignature {
    Call,
    Constructor,
}

impl<'a, C: Config> ParserImpl<'a, C> {
    /* ------------------- Enum ------------------ */
    pub(crate) fn parse_ts_enum_statement(&mut self, stmt_ctx: StatementContext) -> Statement<'a> {
        let start = self.cur_start();
        let decl = self.context_remove(Context::Await, |p| {
            p.parse_ts_enum_declaration(start, &Modifiers::empty(), false)
        });
        if stmt_ctx.is_single_statement() {
            self.error(diagnostics::declaration_single_statement(decl.span));
        }
        Statement::TSEnumDeclaration(decl)
    }

    /// `https://www.typescriptlang.org/docs/handbook/enums.html`
    pub(crate) fn parse_ts_enum_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
        r#const: bool,
    ) -> ArenaBox<'a, TSEnumDeclaration<'a>> {
        self.bump_any(); // bump `enum`
        let id = self.parse_ts_type_binding_identifier("Enum");
        let body = self.parse_ts_enum_body();
        let span = self.end_span(start);
        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare, ModifierKind::Const]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );
        TSEnumDeclaration::boxed(span, id, body, r#const, modifiers.contains_declare(), self)
    }

    pub(crate) fn parse_ts_enum_body(&mut self) -> TSEnumBody<'a> {
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.expect(Kind::LCurly);
        let (members, _) =
            self.context_remove(Context::Await | Context::Yield | Context::TopLevel, |p| {
                p.parse_delimited_list(
                    Kind::RCurly,
                    Kind::Comma,
                    opening_span,
                    Self::parse_ts_enum_member,
                )
            });
        self.expect(Kind::RCurly);
        TSEnumBody::new(self.end_span(start), members, self)
    }

    pub(crate) fn parse_ts_enum_member(&mut self) -> TSEnumMember<'a> {
        let start = self.cur_start();
        let id = self.parse_ts_enum_member_name();
        let name = match &id {
            TSEnumMemberName::Identifier(_) => None,
            TSEnumMemberName::String(lit) | TSEnumMemberName::ComputedString(lit) => {
                Some(lit.value)
            }
            TSEnumMemberName::ComputedTemplateString(template) => template.single_quasi(),
        };
        if let Some(name) = name.and_then(JSStr::as_str)
            && matches!(name.as_bytes().first(), Some(b'0'..=b'9' | b'-'))
        {
            let number = name.string_to_number();
            if number.is_finite() && number.to_js_compact_str() == name {
                self.error(diagnostics::enum_member_cannot_have_numeric_name(id.span()));
            }
        }
        let initializer = if self.eat(Kind::Eq) {
            Some(self.parse_assignment_expression_or_higher())
        } else {
            None
        };
        TSEnumMember::new(self.end_span(start), id, initializer, self)
    }

    fn parse_ts_enum_member_name(&mut self) -> TSEnumMemberName<'a> {
        match self.cur_kind() {
            Kind::Str => {
                let literal = self.parse_known_literal_string();
                TSEnumMemberName::String(self.alloc(literal))
            }
            Kind::LBrack => match self.parse_computed_property_name() {
                Expression::StringLiteral(literal) => TSEnumMemberName::ComputedString(literal),
                Expression::TemplateLiteral(template) if template.is_no_substitution_template() => {
                    TSEnumMemberName::ComputedTemplateString(template)
                }
                Expression::NumericLiteral(literal) => {
                    let error = diagnostics::enum_member_cannot_have_numeric_name(literal.span());
                    self.fatal_error(error)
                }
                expr => {
                    let error =
                        diagnostics::computed_property_names_not_allowed_in_enums(expr.span());
                    self.fatal_error(error)
                }
            },
            Kind::NoSubstitutionTemplate | Kind::TemplateHead => {
                let error = diagnostics::computed_property_names_not_allowed_in_enums(
                    self.cur_token().span(),
                );
                self.fatal_error(error)
            }
            kind if kind.is_number() => {
                let error =
                    diagnostics::enum_member_cannot_have_numeric_name(self.cur_token().span());
                self.fatal_error(error)
            }
            _ => {
                let ident_name = self.parse_identifier_name();
                TSEnumMemberName::Identifier(self.alloc(ident_name))
            }
        }
    }

    /* ------------------- Annotation ----------------- */

    pub(crate) fn parse_ts_type_annotation(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeAnnotation<'a>>> {
        if !self.is_ts {
            return None;
        }
        if !self.at(Kind::Colon) {
            return None;
        }
        let start = self.cur_start();
        self.bump_any(); // bump ':'
        let type_annotation = self.parse_ts_type();
        Some(TSTypeAnnotation::boxed(self.end_span(start), type_annotation, self))
    }

    pub(crate) fn parse_ts_type_alias_statement(
        &mut self,
        stmt_ctx: StatementContext,
    ) -> Statement<'a> {
        let start = self.cur_start();
        if self.eat_if_next(|next| next.kind().is_binding_identifier() && !next.is_on_new_line()) {
            let decl = self.context_remove(Context::Await, |p| {
                p.parse_ts_type_alias_declaration(start, &Modifiers::empty())
            });
            if stmt_ctx.is_single_statement() {
                self.error(diagnostics::declaration_single_statement(decl.span));
            }
            return Statement::TSTypeAliasDeclaration(decl);
        }
        self.parse_expression_or_labeled_statement()
    }

    pub(crate) fn parse_ts_type_alias_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, TSTypeAliasDeclaration<'a>> {
        let id = self.parse_ts_type_binding_identifier("Type alias");
        let params = self.parse_ts_type_parameters_with_variance();
        // A `const` modifier is only valid on a type parameter of a function, method, or class
        // (TS1277), so reject it on a type alias, e.g. `type T<const U> = ...`.
        if let Some(type_params) = &params {
            for param in &type_params.params {
                if param.r#const {
                    self.error(diagnostics::const_type_parameter(param.span));
                }
            }
        }
        self.expect(Kind::Eq);

        let span = self.cur_token().span();
        let ty = if self.at(Kind::Intrinsic) && self.eat_if_next(|next| next.kind() != Kind::Dot) {
            TSType::new_ts_intrinsic_keyword(span, self)
        } else {
            self.parse_ts_type()
        };

        self.asi();
        let span = self.end_span(start);

        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );

        TSTypeAliasDeclaration::boxed(span, id, params, ty, modifiers.contains_declare(), self)
    }

    /* ---------------------  Interface  ------------------------ */

    /// Parse a type declaration's binding identifier and reject reserved built-in type names
    /// (`any`, `string`, `number`, ...).
    #[inline]
    pub(crate) fn parse_ts_type_binding_identifier(
        &mut self,
        syntax_name: &'static str,
    ) -> BindingIdentifier<'a> {
        let kind = self.cur_kind();
        if kind == Kind::Ident {
            return self.parse_plain_binding_identifier();
        }
        self.parse_ts_type_binding_identifier_slow(kind, syntax_name)
    }

    #[cold]
    fn parse_ts_type_binding_identifier_slow(
        &mut self,
        kind: Kind,
        syntax_name: &'static str,
    ) -> BindingIdentifier<'a> {
        let id = self.parse_binding_identifier();
        self.check_reserved_type_name(kind, id.span, syntax_name);
        id
    }

    /// A type declaration's name may not be one of the reserved built-in type names
    /// (`any`, `string`, `number`, ...).
    ///
    /// `Kind::Void` is omitted because it is a reserved keyword and is already rejected
    /// before reaching a valid binding identifier.
    #[cold]
    pub(crate) fn check_reserved_type_name(
        &mut self,
        kind: Kind,
        span: Span,
        syntax_name: &'static str,
    ) {
        if matches!(
            kind,
            Kind::Any
                | Kind::Unknown
                | Kind::Never
                | Kind::Number
                | Kind::BigInt
                | Kind::Boolean
                | Kind::String
                | Kind::Symbol
                | Kind::Object
                | Kind::Undefined
        ) {
            self.error(diagnostics::reserved_type_name(span, kind.to_str(), syntax_name));
        }
    }

    pub(crate) fn parse_ts_interface_statement(
        &mut self,
        stmt_ctx: StatementContext,
    ) -> Statement<'a> {
        let start = self.cur_start();
        if self.eat_if_next(|next| next.kind().is_binding_identifier() && !next.is_on_new_line()) {
            let decl = self.parse_ts_interface_declaration(start, &Modifiers::empty());
            if stmt_ctx.is_single_statement() {
                self.error(diagnostics::declaration_single_statement(decl.span));
            }
            return Statement::TSInterfaceDeclaration(decl);
        }
        self.parse_expression_or_labeled_statement()
    }

    pub(crate) fn parse_ts_interface_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, TSInterfaceDeclaration<'a>> {
        let saved_ctx = self.ctx;
        if self.ctx.has_top_level() {
            self.ctx = self.ctx.and_await(false);
        }
        let id = self.parse_ts_type_binding_identifier("Interface");
        let type_parameters = self.parse_ts_type_parameters_with_variance();
        if let Some(type_parameters) = &type_parameters {
            for param in &type_parameters.params {
                if param.r#const {
                    self.error(diagnostics::const_type_parameter(param.span));
                }
            }
        }
        let (extends, implements) =
            self.parse_heritage_clause(Self::parse_ts_interface_extends_clause);
        let body = self.parse_ts_interface_body();
        self.ctx = saved_ctx;
        let extends = extends.unwrap_or_else(|| ArenaVec::new_in(self));
        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare]),
            true,
            |modifier, allowed| match modifier.kind {
                ModifierKind::Abstract => diagnostics::illegal_abstract_modifier(modifier.span()),
                _ => diagnostics::modifier_cannot_be_used_here(modifier, allowed),
            },
        );
        if let Some((implements_kw_span, implements)) = implements {
            self.error(diagnostics::interface_implements(implements_kw_span));
            for item in &implements {
                self.unassign_comments(item.span);
            }
        }
        TSInterfaceDeclaration::boxed(
            self.end_span(start),
            id,
            type_parameters,
            extends,
            body,
            modifiers.contains_declare(),
            self,
        )
    }

    fn parse_ts_interface_extends_clause(&mut self) -> ArenaVec<'a, TSInterfaceHeritage<'a>> {
        let extends_span = self.cur_token().span();
        self.bump_any(); // bump `extends`

        let mut extends = BufferedVec::<_, 1>::new(ArenaVec::new_in(self));
        if self.at(Kind::LCurly) {
            self.error(diagnostics::empty_extends_clause(extends_span));
            return extends.into_vec();
        }
        loop {
            let start = self.cur_start();
            let (type_name, type_argument) = if self.at(Kind::This)
                || self
                    .cur_kind()
                    .is_identifier_reference(self.ctx.has_yield(), self.ctx.has_await())
            {
                let checkpoint = self.checkpoint();
                let has_this = self.at(Kind::This);
                let type_name = self.parse_ts_interface_heritage_type_name(start);
                let type_argument = self.try_parse_type_arguments();
                if matches!(
                    self.cur_kind(),
                    Kind::Comma | Kind::LCurly | Kind::Extends | Kind::Implements | Kind::Eof
                ) {
                    if has_this {
                        self.error(diagnostics::interface_extend(self.end_span(start)));
                    }
                    (type_name, type_argument)
                } else {
                    self.rewind(checkpoint);
                    (self.parse_invalid_ts_interface_heritage_type_name(), None)
                }
            } else {
                (self.parse_invalid_ts_interface_heritage_type_name(), None)
            };
            extends.push(TSInterfaceHeritage::new(
                self.end_span(start),
                type_name,
                type_argument,
                self,
            ));

            if !self.at(Kind::Comma) {
                break;
            }
            let comma_span = self.cur_token().span();
            self.bump_any();
            if self.at(Kind::LCurly) {
                self.error(diagnostics::trailing_comma_not_allowed(comma_span));
                break;
            }
        }

        extends.into_vec()
    }

    fn parse_ts_interface_heritage_type_name(&mut self, start: u32) -> TSTypeName<'a> {
        let left = if self.at(Kind::This) {
            self.bump_any();
            TSTypeName::new_this_expression(self.end_span(start), self)
        } else {
            let kind = self.cur_kind();
            debug_assert!(kind.is_identifier_reference(false, false));
            self.check_identifier(kind, self.ctx);
            let (span, name) = self.parse_identifier_kind(Kind::Ident);
            TSTypeName::new_identifier_reference(span, name, self)
        };
        if self.at(Kind::Dot) { self.parse_ts_qualified_type_name(start, left) } else { left }
    }

    fn parse_invalid_ts_interface_heritage_type_name(&mut self) -> TSTypeName<'a> {
        let checkpoint = self.comment_checkpoint();
        let expression = self.parse_assignment_expression_or_higher();
        let expression_span = expression.span();
        self.error(diagnostics::interface_extend(expression_span));
        self.discard_comments(checkpoint);
        TSTypeName::new_this_expression(SPAN, self)
    }

    fn parse_ts_interface_body(&mut self) -> ArenaBox<'a, TSInterfaceBody<'a>> {
        let start = self.cur_start();
        let body_list =
            self.parse_normal_list(Kind::LCurly, Kind::RCurly, Self::parse_ts_type_signature);
        TSInterfaceBody::boxed(self.end_span(start), body_list, self)
    }

    pub(crate) fn parse_ts_type_signature(&mut self) -> TSSignature<'a> {
        let start = self.cur_start();
        let kind = self.cur_kind();

        if matches!(kind, Kind::LParen | Kind::LAngle) {
            return self.parse_signature_member(start, CallOrConstructorSignature::Call);
        }

        if kind == Kind::New
            && self.eat_if_next(|next| matches!(next.kind(), Kind::LParen | Kind::LAngle))
        {
            return self.parse_signature_member(start, CallOrConstructorSignature::Constructor);
        }

        let modifiers = self.parse_modifiers(
            /* permit_const_as_modifier */ true,
            /* stop_on_start_of_class_static_block */ false,
        );

        if self.is_index_signature() {
            self.verify_modifiers(
                &modifiers,
                ModifierKinds::new([ModifierKind::Readonly]),
                true,
                diagnostics::cannot_appear_on_an_index_signature,
            );
            return TSSignature::TSIndexSignature(
                self.parse_index_signature_declaration(start, &modifiers),
            );
        }

        if self.parse_contextual_modifier(Kind::Get) {
            return self.parse_getter_setter_signature_member(
                start,
                TSMethodSignatureKind::Get,
                &modifiers,
            );
        }

        if self.parse_contextual_modifier(Kind::Set) {
            return self.parse_getter_setter_signature_member(
                start,
                TSMethodSignatureKind::Set,
                &modifiers,
            );
        }

        self.verify_modifiers(
            &modifiers,
            ModifierKinds::new([ModifierKind::Readonly]),
            true,
            diagnostics::cannot_appear_on_a_type_member,
        );

        self.parse_property_or_method_signature(start, &modifiers)
    }

    pub(crate) fn is_index_signature(&mut self) -> bool {
        if !self.at(Kind::LBrack) {
            return false;
        }
        let checkpoint = self.lexer.checkpoint();
        let is_index = self.is_unambiguously_index_signature();
        self.lexer.rewind(checkpoint);
        is_index
    }

    fn is_unambiguously_index_signature(&mut self) -> bool {
        let mut kind = self.lexer.next_token().kind();
        if kind == Kind::Dot3 {
            return true;
        }
        if kind.is_modifier_kind() {
            kind = self.lexer.next_token().kind();
            if kind.is_binding_identifier() {
                return true;
            }
        } else if !kind.is_binding_identifier() {
            return false;
        } else {
            kind = self.lexer.next_token().kind();
        }
        if matches!(kind, Kind::Colon | Kind::Comma) {
            return true;
        }
        if kind != Kind::Question {
            return false;
        }
        matches!(self.lexer.next_token().kind(), Kind::Colon | Kind::Comma | Kind::RBrack)
    }

    /* ----------------------- Namespace & Module ----------------------- */

    fn parse_ts_module_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> Declaration<'a> {
        let kind = if self.eat(Kind::Namespace) {
            TSNamespaceDeclarationKind::Namespace
        } else {
            self.expect(Kind::Module);
            if self.at(Kind::Str) {
                return Declaration::TSExternalModuleDeclaration(
                    self.parse_ambient_external_module_declaration(start, modifiers),
                );
            }
            TSNamespaceDeclarationKind::Module
        };
        let id = self.parse_binding_identifier();
        Declaration::TSNamespaceDeclaration(
            self.parse_module_or_namespace_declaration(start, kind, modifiers, id),
        )
    }

    fn parse_ambient_external_module_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, TSExternalModuleDeclaration<'a>> {
        let id = self.parse_known_literal_string();
        if !self.ctx.has_ambient() {
            self.error(diagnostics::quoted_module_name_only_allowed_in_ambient_module(id.span()));
        }
        let attributes =
            self.eat(Kind::With).then(|| self.parse_ts_module_declaration_attributes());
        let body = if self.at(Kind::LCurly) {
            // External module body (`declare module "x" {}`); `import`/`export` are allowed here.
            let block = self.parse_ts_module_block(/* in_ts_namespace_body */ false);
            Some(self.alloc(block))
        } else {
            self.asi();
            None
        };
        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );
        TSExternalModuleDeclaration::boxed(
            self.end_span(start),
            id,
            attributes,
            body,
            modifiers.contains_declare(),
            self,
        )
    }

    fn parse_ts_module_declaration_attributes(&mut self) -> ArenaBox<'a, WithClause<'a>> {
        let start = self.cur_start();
        let attributes = self.parse_normal_list(
            Kind::LCurly,
            Kind::RCurly,
            Self::parse_ts_module_declaration_attribute,
        );
        WithClause::boxed(self.end_span(start), WithClauseKeyword::With, attributes, self)
    }

    fn parse_ts_module_declaration_attribute(&mut self) -> ImportAttribute<'a> {
        let start = self.cur_start();
        if self.parse_contextual_modifier(Kind::Readonly) {
            self.error(diagnostics::import_attribute_cannot_be_readonly(self.end_span(start)));
        }
        let key = match self.cur_kind() {
            Kind::Str => {
                let literal = self.parse_known_literal_string();
                if literal.value == "resolution-mode" {
                    self.error(diagnostics::invalid_ts_import_attribute_key(literal.span));
                }
                ImportAttributeKey::StringLiteral(literal)
            }
            kind if kind.is_identifier_name() => {
                ImportAttributeKey::Identifier(self.parse_identifier_name())
            }
            _ => return self.unexpected(),
        };
        self.expect(Kind::Colon);
        let value = match self.cur_kind() {
            Kind::Str => self.parse_known_literal_string(),
            Kind::NoSubstitutionTemplate | Kind::TemplateHead => {
                let span = self.parse_template_literal(false).span;
                self.error(diagnostics::ts_import_attribute_value_must_be_string_literal(span));
                // Recover with a placeholder since attribute values can only be string literals.
                StringLiteral::new(span, "", None, self)
            }
            _ => {
                return self.fatal_error(
                    diagnostics::ts_import_attribute_value_must_be_string_literal(
                        self.cur_token().span(),
                    ),
                );
            }
        };
        let span = self.end_span(start);
        self.parse_type_member_semicolon();
        ImportAttribute::new(span, key, value, self)
    }

    /// Validate a statement that appears directly in an *internal* namespace body
    /// (`namespace N {}` / `module N {}`). Module-referencing `import`/`export` forms are not
    /// permitted there. Called inline from `parse_statement_list_item` while `Context::TsNamespace`
    /// is set, so the body is never iterated a second time. External modules
    /// (`declare module "x" {}`) never set the flag, so they remain unrestricted.
    pub(crate) fn check_namespace_body_statement(&mut self, stmt: &Statement<'a>) {
        match stmt {
            Statement::ExportDefaultDeclaration(decl) => {
                self.error(diagnostics::default_export_in_namespace(decl.span));
            }
            Statement::TSExportAssignment(decl) => {
                self.error(diagnostics::export_assignment_in_namespace(decl.span));
            }
            // `export { ... } from "..."` (re-export from a module). A bare `export { ... }`
            // with no module source re-exports locals and is allowed in a namespace.
            Statement::ExportFromDeclaration(decl) => {
                self.error(diagnostics::export_in_namespace(decl.span));
            }
            // `export import x = require("...")` is wrapped in an export declaration.
            Statement::ExportDeclaration(decl)
                if matches!(
                    &decl.declaration,
                    Declaration::TSImportEqualsDeclaration(import_decl)
                        if import_decl.module_reference.is_external()
                ) =>
            {
                self.error(diagnostics::import_in_namespace(decl.span));
            }
            Statement::ExportAllDeclaration(decl) => {
                self.error(diagnostics::export_in_namespace(decl.span));
            }
            Statement::TSNamespaceExportDeclaration(decl) => {
                self.error(diagnostics::global_export_in_namespace(decl.span));
            }
            // ES `import "..."` / `import ... from "..."`.
            Statement::ImportDeclaration(decl) => {
                self.error(diagnostics::import_in_namespace(decl.span));
            }
            // `import x = require("...")` references a module; `import x = A.B` is allowed.
            Statement::TSImportEqualsDeclaration(decl)
                if matches!(
                    decl.module_reference,
                    TSModuleReference::ExternalModuleReference(_)
                ) =>
            {
                self.error(diagnostics::import_in_namespace(decl.span));
            }
            _ => {}
        }
    }

    fn parse_ts_module_block(&mut self, in_ts_namespace_body: bool) -> TSModuleBlock<'a> {
        let start = self.cur_start();
        self.expect(Kind::LCurly);
        // Remove TopLevel context for module block
        let (directives, statements) = self.context_remove(Context::TopLevel, |p| {
            p.parse_directives_and_statements(in_ts_namespace_body)
        });
        self.expect(Kind::RCurly);
        TSModuleBlock::new(self.end_span(start), directives, statements, self)
    }

    fn parse_module_or_namespace_declaration(
        &mut self,
        start: u32,
        kind: TSNamespaceDeclarationKind,
        modifiers: &Modifiers,
        id: BindingIdentifier<'a>,
    ) -> ArenaBox<'a, TSNamespaceDeclaration<'a>> {
        let body = if self.eat(Kind::Dot) {
            let start = self.cur_start();
            let id = if self.cur_kind().is_identifier_name() {
                let (span, name) = self.parse_identifier_kind(Kind::Ident);
                BindingIdentifier::new(span, name, self)
            } else {
                self.unexpected()
            };
            let decl =
                self.parse_module_or_namespace_declaration(start, kind, &Modifiers::empty(), id);
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(decl)
        } else {
            // Internal namespace body — validate each statement inline as it is parsed
            // (see `check_namespace_body_statement`), avoiding a second pass over the body.
            let block = self.parse_ts_module_block(/* in_ts_namespace_body */ true);
            TSNamespaceDeclarationBody::TSModuleBlock(self.alloc(block))
        };
        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );
        TSNamespaceDeclaration::boxed(
            self.end_span(start),
            id,
            body,
            kind,
            modifiers.contains_declare(),
            self,
        )
    }

    fn parse_ts_global_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, TSGlobalDeclaration<'a>> {
        let keyword_start = self.cur_start();
        self.expect(Kind::Global);
        let keyword_span = self.end_span(keyword_start);

        let body = self.parse_ts_module_block(/* in_ts_namespace_body */ false);

        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );

        TSGlobalDeclaration::boxed(
            self.end_span(start),
            keyword_span,
            body,
            modifiers.contains_declare(),
            self,
        )
    }

    /* ----------------------- declare --------------------- */

    pub(crate) fn parse_ts_declaration_statement(
        &mut self,
        start: u32,
        stmt_ctx: StatementContext,
    ) -> Statement<'a> {
        let reserved_ctx = self.ctx;
        let modifiers = self.eat_modifiers_before_declaration();
        if let Some(modifier) = modifiers.get(ModifierKind::Declare)
            && reserved_ctx.has_ambient()
            && !reserved_ctx.has_top_level()
        {
            self.error(diagnostics::declare_in_ambient_context(modifier.span()));
        }
        self.ctx = self
            .ctx
            .union_ambient_if(modifiers.contains_declare())
            .and_await(modifiers.contains_async());
        let decl = self.parse_declaration(start, &modifiers, ArenaVec::new_in(self));
        self.ctx = reserved_ctx;
        // A TypeScript declaration (`interface`, `type`, `enum`, `namespace`, …) is a
        // `Declaration`, not a `Statement`, so it cannot stand alone as the body of
        // `if`/`for`/`while`/`with`/a label — it must be wrapped in a block.
        if stmt_ctx.is_single_statement() {
            self.error(diagnostics::declaration_single_statement(decl.span()));
        }
        Statement::from(decl)
    }

    pub(crate) fn parse_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
        decorators: ArenaVec<'a, Decorator<'a>>,
    ) -> Declaration<'a> {
        let kind = self.cur_kind();
        if kind == Kind::Class {
            let decl = self.parse_class_declaration(start, modifiers, decorators);
            return Declaration::ClassDeclaration(decl);
        }
        self.report_decorators_not_valid_here(decorators);
        match kind {
            Kind::Var | Kind::Let | Kind::Const => {
                let decl_kind = self.get_variable_declaration_kind();
                self.bump_any();
                if kind == Kind::Const && self.is_ts && self.at(Kind::Enum) {
                    return Declaration::TSEnumDeclaration(
                        self.parse_ts_enum_declaration(start, modifiers, true),
                    );
                }
                self.verify_modifiers(
                    modifiers,
                    ModifierKinds::new([ModifierKind::Declare]),
                    true,
                    diagnostics::modifier_cannot_be_used_here,
                );
                let decl = self.parse_variable_declaration(
                    start,
                    decl_kind,
                    VariableDeclarationParent::Statement,
                    modifiers.contains_declare(),
                );
                Declaration::VariableDeclaration(decl)
            }
            Kind::Using if self.is_using_declaration() => {
                self.expect(Kind::Using);
                let identifier = self.parse_identifier_kind(self.cur_kind()).1.as_str();
                self.fatal_error(diagnostics::using_declaration_cannot_be_exported(
                    identifier,
                    self.end_span(start),
                ))
            }
            Kind::Await if self.is_using_statement() => {
                self.expect(Kind::Await);
                self.expect(Kind::Using);
                let identifier = self.parse_identifier_kind(self.cur_kind()).1.as_str();
                self.fatal_error(diagnostics::using_declaration_cannot_be_exported(
                    identifier,
                    self.end_span(start),
                ))
            }
            Kind::Import => {
                self.verify_modifiers(
                    modifiers,
                    ModifierKinds::new([ModifierKind::Export]),
                    true,
                    |modifier, allowed| match modifier.kind {
                        ModifierKind::Declare => {
                            diagnostics::declare_modifier_on_import(modifier.span())
                        }
                        ModifierKind::Abstract => {
                            diagnostics::illegal_abstract_modifier(modifier.span())
                        }
                        _ => diagnostics::modifier_cannot_be_used_here(modifier, allowed),
                    },
                );
                self.bump_any();
                let token = self.cur_token();
                let mut import_kind = ImportOrExportKind::Value;
                let mut identifier = self.parse_binding_identifier();
                if self.is_ts
                    && token.kind() == Kind::Type
                    && self.cur_kind().is_binding_identifier()
                {
                    // `import type something ...`
                    identifier = self.parse_known_binding_identifier();
                    import_kind = ImportOrExportKind::Type;
                }
                self.parse_ts_import_equals_declaration(import_kind, identifier, start)
            }
            Kind::Module | Kind::Namespace if self.is_ts => {
                self.parse_ts_module_declaration(start, modifiers)
            }
            Kind::Global if self.is_ts => {
                let decl = self.parse_ts_global_declaration(start, modifiers);
                Declaration::TSGlobalDeclaration(decl)
            }
            Kind::Type if self.is_ts => {
                self.bump_any();
                Declaration::TSTypeAliasDeclaration(
                    self.parse_ts_type_alias_declaration(start, modifiers),
                )
            }
            Kind::Enum if self.is_ts => Declaration::TSEnumDeclaration(
                self.parse_ts_enum_declaration(start, modifiers, false),
            ),
            Kind::Interface if self.is_ts => {
                self.bump_any();
                Declaration::TSInterfaceDeclaration(
                    self.parse_ts_interface_declaration(start, modifiers),
                )
            }
            _ if self.at_function_with_async() => {
                let declare = modifiers.contains(ModifierKind::Declare);
                if declare {
                    let decl = self.parse_ts_declare_function(start, modifiers);
                    Declaration::FunctionDeclaration(decl)
                } else if self.is_ts {
                    let decl =
                        self.parse_ts_function_impl(start, FunctionKind::Declaration, modifiers);
                    Declaration::FunctionDeclaration(decl)
                } else {
                    let start = self.cur_start();
                    let r#async = self.eat(Kind::Async);
                    let decl = self.parse_function_impl(start, r#async, FunctionKind::Declaration);
                    Declaration::FunctionDeclaration(decl)
                }
            }
            _ => self.unexpected(),
        }
    }

    pub(crate) fn parse_ts_declare_function(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, Function<'a>> {
        let r#async = modifiers.contains(ModifierKind::Async);
        self.expect(Kind::Function);
        let generator = self.eat(Kind::Star).then_some(self.prev_token_end - 1);
        let func_kind = FunctionKind::TSDeclaration;
        let id = self.parse_function_id(func_kind, r#async, generator.is_some());
        self.parse_function(
            start,
            id,
            r#async,
            generator,
            func_kind,
            FormalParameterKind::FormalParameter,
            modifiers,
        )
    }

    pub(crate) fn parse_ts_type_assertion(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.expect(Kind::LAngle);
        let type_annotation = self.parse_ts_type();
        self.expect(Kind::RAngle);
        let lhs_start = self.cur_start();
        let expression = self.parse_unary_expression_or_higher(lhs_start);
        let span = self.end_span(start);

        if matches!(self.source_type.extension(), Some(FileExtension::Mts | FileExtension::Cts)) {
            self.error(diagnostics::jsx_type_assertion_in_mts_cts(span));
        }

        Expression::new_ts_type_assertion(span, type_annotation, expression, self)
    }

    pub(crate) fn parse_ts_import_equals_declaration(
        &mut self,
        import_kind: ImportOrExportKind,
        identifier: BindingIdentifier<'a>,
        start: u32,
    ) -> Declaration<'a> {
        self.expect(Kind::Eq);

        let reference_start = self.cur_start();
        let module_reference =
            if self.at(Kind::Require) && self.eat_if_next(|next| next.kind() == Kind::LParen) {
                self.advance(Kind::LParen);
                let expression = self.parse_literal_string();
                self.expect(Kind::RParen);
                // `import x = require("x")` makes a TypeScript source a module, like `export =`.
                if self.ctx.has_top_level() {
                    self.module_record_builder.set_module_syntax();
                }
                TSModuleReference::new_external_module_reference(
                    self.end_span(reference_start),
                    expression,
                    self,
                )
            } else {
                self.parse_ts_module_reference(reference_start)
            };

        self.asi();

        let span = self.end_span(start);

        if !self.is_ts {
            self.error(diagnostics::import_equals_can_only_be_used_in_typescript_files(span));
        }
        // `import type Foo = Bar.Baz` is not allowed; `import type Foo = require('./foo')` is.
        if import_kind.is_type() && !module_reference.is_external() {
            self.error(diagnostics::import_alias_cannot_use_import_type(span));
        }

        Declaration::new_ts_import_equals_declaration(
            span,
            identifier,
            module_reference,
            import_kind,
            self,
        )
    }

    /// Parse `TSModuleReference` for `import x = foo` or `import x = foo.bar`.
    ///
    /// Reports reserved words such as `this` or `true` in any part of the name, and parses them
    /// as identifiers to recover.
    fn parse_ts_module_reference(&mut self, start: u32) -> TSModuleReference<'a> {
        self.check_ts_module_reference_name();
        let mut type_name = if self.cur_kind().is_identifier_name() {
            let (span, name) = self.parse_identifier_kind(Kind::Ident);
            TSTypeName::new_identifier_reference(span, name, self)
        } else {
            return self.unexpected();
        };
        while self.eat(Kind::Dot) {
            self.check_ts_module_reference_name();
            let right = self.parse_identifier_name();
            type_name =
                TSTypeName::new_qualified_name(self.end_span(start), type_name, right, self);
        }

        match type_name {
            TSTypeName::IdentifierReference(ident) => TSModuleReference::IdentifierReference(ident),
            TSTypeName::QualifiedName(qualified) => TSModuleReference::QualifiedName(qualified),
            TSTypeName::ThisExpression(_) => {
                unreachable!("module references are built without ThisExpression")
            }
        }
    }

    fn check_ts_module_reference_name(&mut self) {
        let kind = self.cur_kind();
        // TypeScript accepts `await` and `yield` here.
        if kind.is_reserved_keyword() && !matches!(kind, Kind::Await | Kind::Yield) {
            self.error(diagnostics::identifier_reserved_word(
                self.cur_token().span(),
                kind.to_str(),
            ));
        }
    }

    pub(crate) fn parse_ts_this_parameter(&mut self) -> ArenaBox<'a, TSThisParameter<'a>> {
        let start = self.cur_start();
        self.bump_any();
        let this_span = self.end_span(start);

        let type_annotation = self.parse_ts_type_annotation();
        TSThisParameter::boxed(self.end_span(start), this_span, type_annotation, self)
    }

    /// Check if the parser is at the start of a TypeScript declaration.
    pub(crate) fn at_start_of_ts_declaration(&mut self) -> bool {
        let mut kind = self.cur_kind();
        match kind {
            Kind::Var | Kind::Let | Kind::Const | Kind::Function | Kind::Class | Kind::Enum => {
                return true;
            }
            Kind::Interface
            | Kind::Type
            | Kind::Module
            | Kind::Namespace
            | Kind::Abstract
            | Kind::Accessor
            | Kind::Async
            | Kind::Declare
            | Kind::Private
            | Kind::Protected
            | Kind::Public
            | Kind::Readonly
            | Kind::Global
            | Kind::Import
            | Kind::Export
            | Kind::Static => {}
            _ => return false,
        }

        let checkpoint = self.lexer.checkpoint();
        let result = loop {
            match kind {
                Kind::Var | Kind::Let | Kind::Const | Kind::Function | Kind::Class | Kind::Enum => {
                    break true;
                }
                Kind::Interface | Kind::Type => {
                    let next = self.lexer.next_token();
                    break next.kind().is_binding_identifier() && !next.is_on_new_line();
                }
                Kind::Module | Kind::Namespace => {
                    let next = self.lexer.next_token();
                    break !next.is_on_new_line()
                        && (next.kind().is_binding_identifier() || next.kind() == Kind::Str);
                }
                Kind::Abstract
                | Kind::Accessor
                | Kind::Async
                | Kind::Declare
                | Kind::Private
                | Kind::Protected
                | Kind::Public
                | Kind::Readonly => {
                    let next = self.lexer.next_token();
                    if next.is_on_new_line() {
                        break false;
                    }
                    kind = next.kind();
                }
                Kind::Global => {
                    break matches!(
                        self.lexer.next_token().kind(),
                        Kind::Ident | Kind::LCurly | Kind::Export
                    );
                }
                Kind::Import => {
                    let next = self.lexer.next_token().kind();
                    break matches!(next, Kind::Str | Kind::Star | Kind::LCurly)
                        || next.is_identifier();
                }
                Kind::Export => {
                    let mut next = self.lexer.next_token().kind();
                    if next == Kind::Type {
                        next = self.lexer.next_token().kind();
                    }
                    // This allows constructs like
                    // `export *`, `export default`, `export {}`, `export = {}` along with all
                    // export [declaration]
                    if matches!(
                        next,
                        Kind::Eq | Kind::Star | Kind::Default | Kind::LCurly | Kind::At | Kind::As
                    ) {
                        break true;
                    }
                    kind = next;
                }
                Kind::Static => {
                    kind = self.lexer.next_token().kind();
                }
                _ => break false,
            }
        };
        self.lexer.rewind(checkpoint);
        result
    }
}
