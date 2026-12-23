use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_semantic::{ReferenceFlags, Scoping};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::scope::ScopeId;
use oxc_traverse::{BoundIdentifier, Traverse};

use crate::{
    common::{class_lowering::ClassLowering, class_transform::ClassTransform},
    context::TraverseCtx,
    decorator::DecoratorMode,
    state::TransformState,
    utils::decorated_class::PrivateNames,
};

mod annotations;
mod class;
mod diagnostics;
mod r#enum;
mod module;
mod namespace;
mod options;
mod rewrite_extensions;

use annotations::TypeScriptAnnotations;
use r#enum::TypeScriptEnum;
use module::TypeScriptModule;
use namespace::TypeScriptNamespace;
pub use options::{RewriteExtensionsMode, TypeScriptOptions};
use rewrite_extensions::TypeScriptRewriteExtensions;

/// [Preset TypeScript](https://babeljs.io/docs/babel-preset-typescript)
///
/// This preset includes the following plugins:
///
/// * [transform-typescript](https://babeljs.io/docs/babel-plugin-transform-typescript)
///
/// This plugin adds support for the types syntax used by the TypeScript programming language.
/// However, this plugin does not add the ability to type-check the JavaScript passed to it.
/// For that, you will need to install and set up TypeScript.
///
/// Note that although the TypeScript compiler tsc actively supports certain JavaScript proposals such as optional chaining (?.),
/// nullish coalescing (??) and class properties (this.#x), this preset does not include these features
/// because they are not the types syntax available in TypeScript only.
/// We recommend using preset-env with preset-typescript if you want to transpile these features.
///
/// This plugin is included in `preset-typescript`.
///
/// ## Example
///
/// In:  `const x: number = 0;`
/// Out: `const x = 0;`
pub struct TypeScript<'a> {
    annotations: TypeScriptAnnotations<'a>,
    r#enum: TypeScriptEnum,
    namespace: TypeScriptNamespace<'a>,
    module: TypeScriptModule,
    rewrite_extensions: Option<TypeScriptRewriteExtensions>,
    // Options
    source_type_is_typescript_definition: bool,
    set_public_class_fields: bool,
    remove_class_fields_without_initializer: bool,
    /// Whether legacy decorators (`experimentalDecorators`) lower decorated members.
    legacy_decorators: bool,
    /// Parameter properties of the entered classes, for [`Self::add_parameter_property_fields`].
    parameter_properties: Vec<(Span, Ident<'a>)>,
    /// Entered classes with parameter properties, and where theirs start in
    /// `parameter_properties`. Classes without any push nothing, so most files never allocate.
    parameter_properties_starts: Vec<(ScopeId, usize)>,
    /// See [`Self::computed_key_marker`].
    computed_key_marker: Option<BoundIdentifier<'a>>,
    /// Enclosing private declarations that direct eval could reference by string.
    eval_private_names: PrivateNames<'a>,
}

impl<'a> TypeScript<'a> {
    pub fn new(
        options: &TypeScriptOptions,
        decorator_mode: DecoratorMode,
        state: &TransformState<'a>,
    ) -> Self {
        Self {
            annotations: TypeScriptAnnotations::new(options),
            r#enum: TypeScriptEnum::new(options.optimize_const_enums, options.optimize_enums),
            namespace: TypeScriptNamespace::new(options),
            module: TypeScriptModule::new(options.only_remove_type_imports, state.module),
            rewrite_extensions: TypeScriptRewriteExtensions::new(options),
            source_type_is_typescript_definition: state.source_type.is_typescript_definition(),
            set_public_class_fields: state.assumptions.set_public_class_fields,
            remove_class_fields_without_initializer: !options.allow_declare_fields
                || options.remove_class_fields_without_initializer,
            legacy_decorators: decorator_mode.is_legacy(),
            parameter_properties: Vec::new(),
            parameter_properties_starts: Vec::new(),
            computed_key_marker: None,
            eval_private_names: PrivateNames::default(),
        }
    }

    /// Whether this transform turns the class's fields into assignments, as with
    /// `useDefineForClassFields: false`. This also converts its parameter properties.
    fn assigns_fields(&self, lowering: ClassLowering) -> bool {
        self.set_public_class_fields && !lowering.lowers_fields()
    }

    /// Whether lowered constructor parameter properties get a field declaration, as
    /// `tsc` does when standard decorators lower the fields of a class on a target
    /// that keeps them native. `tsc` then assigns the parameter property after the
    /// other fields' initializers.
    fn declares_lowered_parameter_property_fields(&self, ctx: &TraverseCtx<'a>) -> bool {
        !self.set_public_class_fields
            && matches!(ctx.state.class_transform, ClassTransform::StandardDecorators { .. })
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for TypeScript<'a> {
    fn enter_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.source_type_is_typescript_definition {
            // Output empty file for TS definitions
            program.directives.clear();
            program.hashbang = None;
            program.body.clear();
        } else {
            program.source_type = program.source_type.with_javascript(true);
            self.namespace.enter_program(program, ctx);
            self.module.enter_program(program, ctx);
        }
    }

    fn exit_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.exit_program(program, ctx);
        self.module.exit_program(program, ctx);
        ctx.scoping.delete_typescript_bindings();
    }

    fn enter_arrow_function_expression(
        &mut self,
        expr: &mut ArrowFunctionExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_arrow_function_expression(expr, ctx);
    }

    fn enter_variable_declarator(
        &mut self,
        decl: &mut VariableDeclarator<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_variable_declarator(decl, ctx);
    }

    fn enter_call_expression(&mut self, expr: &mut CallExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_call_expression(expr, ctx);
    }

    fn enter_chain_element(&mut self, element: &mut ChainElement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_chain_element(element, ctx);
    }

    fn enter_class(&mut self, class: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        let lowering = ctx.state.class_lowering_of(class.scope_id());
        if self.set_public_class_fields
            && ctx.scoping().scope_flags(class.scope_id()).contains_direct_eval()
        {
            for element in &class.body.body {
                if let Some(PropertyKey::PrivateIdentifier(name)) = element.property_key() {
                    self.eval_private_names.visit_private_identifier(name);
                }
            }
        }
        self.annotations.enter_class(class, ctx);

        if lowering.lowers_fields() {
            // Erase type-only fields before class-properties lowers the rest.
            self.remove_uninitialized_class_fields(class, ctx);
            self.convert_decorated_declare_field_keys(class, lowering, ctx);
            // Standard decorators lower the fields of this class on a target that keeps
            // them native. `tsc` keeps its native-field order there: declare the
            // parameter property, initialize the other fields, then assign it. Declare
            // it here so class-properties lowers the declaration with the other fields.
            if self.declares_lowered_parameter_property_fields(ctx) {
                let mut properties = Vec::new();
                Self::collect_parameter_properties(class, &mut properties);
                if !properties.is_empty() {
                    Self::add_parameter_property_fields(class, &properties, ctx);
                }
            }
        } else if self.assigns_fields(lowering) {
            self.transform_class_fields(class, lowering, ctx);
        } else {
            self.convert_decorated_declare_field_keys(class, lowering, ctx);
            // Define semantics: parameter properties also get field declarations.
            let start = self.parameter_properties.len();
            Self::collect_parameter_properties(class, &mut self.parameter_properties);
            if self.parameter_properties.len() > start {
                self.parameter_properties_starts.push((class.scope_id(), start));
            }
        }
    }

    fn exit_class(&mut self, class: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.exit_class(class, ctx);

        let lowering = ctx.state.class_lowering_of(class.scope_id());
        if lowering.lowers_fields() {
            return;
        }
        self.remove_uninitialized_class_fields(class, ctx);
        if let Some((_, start)) =
            self.parameter_properties_starts.pop_if(|(scope_id, _)| *scope_id == class.scope_id())
        {
            Self::add_parameter_property_fields(class, &self.parameter_properties[start..], ctx);
            self.parameter_properties.truncate(start);
        }
    }

    fn enter_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        self.r#enum.enter_expression(expr, ctx);
        self.annotations.enter_expression(expr, ctx);
    }

    fn enter_simple_assignment_target(
        &mut self,
        target: &mut SimpleAssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_simple_assignment_target(target, ctx);
    }

    fn enter_assignment_target(
        &mut self,
        target: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_assignment_target(target, ctx);
    }

    fn enter_formal_parameter(
        &mut self,
        param: &mut FormalParameter<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_formal_parameter(param, ctx);
    }

    fn exit_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.exit_function(func, ctx);
    }

    fn enter_jsx_opening_element(
        &mut self,
        elem: &mut JSXOpeningElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_jsx_opening_element(elem, ctx);
    }

    fn enter_method_definition(
        &mut self,
        def: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_method_definition(def, ctx);
        if !def.kind.is_constructor() {
            return;
        }
        let class_scope_id = ctx.current_scope_id();
        let lowering = ctx.state.class_lowering_of(class_scope_id);
        // Convert parameter properties, unless `transform_class_fields` already did.
        if self.assigns_fields(lowering) {
            return;
        }
        if lowering.lowers_fields() {
            // Class-properties lowered this class's fields, and inserted the
            // private-method install and decorator callbacks into the constructor.
            // Parameter properties belong after them, like `tsc` orders them.
            let positions = ctx.state.take_constructor_inits(class_scope_id);
            Self::transform_lowered_class_constructor(
                def,
                positions,
                self.set_public_class_fields,
                ctx.state.class_transform,
                ctx,
            );
        } else {
            // Native fields with define semantics: assign after `super()`, after the
            // native field initializers have run.
            Self::transform_class_constructor(def, ctx);
        }
    }

    fn enter_new_expression(&mut self, expr: &mut NewExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_new_expression(expr, ctx);
    }

    fn enter_property_definition(
        &mut self,
        def: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_property_definition(def, ctx);
    }

    fn enter_accessor_property(
        &mut self,
        def: &mut AccessorProperty<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_accessor_property(def, ctx);
    }

    fn enter_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_statements(stmts, ctx);
    }

    fn enter_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.r#enum.transform_statement(stmt, &self.namespace, ctx);
        self.module.enter_statement(stmt, ctx);
    }

    fn exit_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.r#enum.exit_statements(stmts, ctx);
    }

    fn exit_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.exit_statement(stmt, ctx);
    }

    fn enter_if_statement(&mut self, stmt: &mut IfStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_if_statement(stmt, ctx);
    }

    fn enter_while_statement(&mut self, stmt: &mut WhileStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_while_statement(stmt, ctx);
    }

    fn enter_do_while_statement(
        &mut self,
        stmt: &mut DoWhileStatement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_do_while_statement(stmt, ctx);
    }

    fn enter_for_statement(&mut self, stmt: &mut ForStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_for_statement(stmt, ctx);
    }

    fn enter_for_in_statement(&mut self, stmt: &mut ForInStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_for_in_statement(stmt, ctx);
    }

    fn enter_for_of_statement(&mut self, stmt: &mut ForOfStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_for_of_statement(stmt, ctx);
    }

    fn enter_tagged_template_expression(
        &mut self,
        expr: &mut TaggedTemplateExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_tagged_template_expression(expr, ctx);
    }

    fn enter_jsx_element(&mut self, elem: &mut JSXElement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_jsx_element(elem, ctx);
    }

    fn enter_jsx_fragment(&mut self, elem: &mut JSXFragment<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_jsx_fragment(elem, ctx);
    }

    fn enter_variable_declaration(
        &mut self,
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.annotations.enter_variable_declaration(decl, ctx);
    }

    fn enter_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_function(func, ctx);
    }

    fn enter_declaration(&mut self, node: &mut Declaration<'a>, ctx: &mut TraverseCtx<'a>) {
        self.module.enter_declaration(node, ctx);
    }

    fn enter_import_declaration(
        &mut self,
        node: &mut ImportDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if let Some(rewrite_extensions) = &mut self.rewrite_extensions {
            rewrite_extensions.enter_import_declaration(node, ctx);
        }
    }

    fn enter_export_all_declaration(
        &mut self,
        node: &mut ExportAllDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if let Some(rewrite_extensions) = &mut self.rewrite_extensions {
            rewrite_extensions.enter_export_all_declaration(node, ctx);
        }
    }

    fn enter_export_from_declaration(
        &mut self,
        node: &mut ExportFromDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if let Some(rewrite_extensions) = &mut self.rewrite_extensions {
            rewrite_extensions.enter_export_from_declaration(node, ctx);
        }
    }

    fn enter_import_expression(
        &mut self,
        node: &mut ImportExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if let Some(rewrite_extensions) = &mut self.rewrite_extensions {
            rewrite_extensions.enter_import_expression(node, ctx);
        }
    }

    fn enter_formal_parameter_rest(
        &mut self,
        node: &mut FormalParameterRest<'a>,
        ctx: &mut oxc_traverse::TraverseCtx<'a, TransformState<'a>>,
    ) {
        self.annotations.enter_formal_parameter_rest(node, ctx);
    }

    fn enter_catch_parameter(&mut self, node: &mut CatchParameter<'a>, ctx: &mut TraverseCtx<'a>) {
        self.annotations.enter_catch_parameter(node, ctx);
    }
}

/// Mark reads in discarded expressions for the same bulk removal as type references.
/// VisitJs skips type annotations, which already have the right flags.
struct EraseReferences<'s>(&'s mut Scoping);

impl<'a> VisitJs<'a> for EraseReferences<'_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        *self.0.get_reference_mut(ident.reference_id()).flags_mut() = ReferenceFlags::Type;
    }
}
