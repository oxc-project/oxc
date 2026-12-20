//! Generator for visitor to convert spans from UTF-8 offsets to UTF-16 offsets.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use rustc_hash::FxHashSet;

use crate::{
    AST_VISIT_CRATE_PATH, Codegen, Generator,
    output::{Output, output_path},
    schema::{Def, FieldDef, PrimitiveDef, Schema, StructDef, TypeDef, TypeId},
    utils::create_ident,
};

use super::define_generator;

/// Generator for visitor to convert spans from UTF-8 offsets to UTF-16 offsets.
pub struct Utf8ToUtf16ConverterGenerator;

define_generator!(Utf8ToUtf16ConverterGenerator);

impl Generator for Utf8ToUtf16ConverterGenerator {
    fn generate(&self, schema: &Schema, codegen: &Codegen) -> Output {
        let output = generate(schema, codegen);
        Output::Rust {
            path: output_path(AST_VISIT_CRATE_PATH, "utf8_to_utf16_converter.rs"),
            tokens: output,
        }
    }
}

/// Generate `VisitMut` impl for `Utf8ToUtf16Converter`.
///
/// For each AST node, update `span.start` first, then convert the node's strings,
/// then visit child nodes, then update `span.end`.
/// This ensures offsets are updated in ascending order
/// (assuming AST has not been modified since it was parsed, so nodes are in original order).
///
/// The only exceptions are:
///
/// * Types where a shorthand syntax means 2 nodes have same span e.g. `const {x} = y;`, `export {x}`.
/// * `TemplateLiteral`s and `TSTemplateLiteralType`s, where `quasis` and `expressions` are interleaved.
/// * Decorators before `export` in `@dec export class C {}` / `@dec export default class {}`
///   have span before the start of `ExportDeclaration` / `ExportDefaultDeclaration` span.
/// * `FormalParameters` where span can include a `TSThisParameter` which is visited before it.
/// * `TSGlobalDeclaration` which has a separate `Span` for `global` keyword.
///
/// Delegate to the custom visitors for these types in `oxc_ast_visit/src/utf8_to_utf16/visit.rs`,
/// which ensure `convert_offset` is always called with offsets in ascending order.
fn generate(schema: &Schema, codegen: &Codegen) -> TokenStream {
    let estree_derive_id = codegen.get_derive_id_by_name("ESTree");
    let span_type_id = schema.type_names["Span"];
    let comment_type_id = schema.type_names["Comment"];

    // Types with custom visitors (see comment above)
    let custom_visitor_type_ids = [
        "FormalParameters",
        "ObjectProperty",
        "BindingProperty",
        "ExportDeclaration",
        "ExportDefaultDeclaration",
        "ExportSpecifier",
        "ImportSpecifier",
        "TemplateLiteral",
        "TSTemplateLiteralType",
        "TSGlobalDeclaration",
    ]
    .map(|type_name| schema.type_names[type_name]);

    let methods = schema.structs().filter_map(|struct_def| {
        // Skip `Comment` because we handle adjusting comment spans separately
        if struct_def.id == comment_type_id {
            return None;
        }

        if !struct_def.generates_derive(estree_derive_id) {
            return None;
        }

        // Skip types in `oxc_syntax` and `napi/parser` crates. They don't appear in ESTree AST.
        if matches!(struct_def.file(schema).krate(), "oxc_syntax" | "napi/parser") {
            return None;
        }

        let has_custom_visitor = custom_visitor_type_ids.contains(&struct_def.id);

        generate_visitor(struct_def, has_custom_visitor, span_type_id, schema)
    });

    quote! {
        use oxc_ast::ast::*;
        use oxc_syntax::scope::ScopeFlags;

        ///@@line_break
        use crate::{
            utf8_to_utf16::Utf8ToUtf16Converter,
            VisitMut, walk_mut,
        };

        ///@@line_break
        impl<'a> VisitMut<'a> for Utf8ToUtf16Converter<'_, 'a> {
            #(#methods)*
        }
    }
}

/// Generate visitor method.
fn generate_visitor(
    struct_def: &StructDef,
    has_custom_visitor: bool,
    span_type_id: TypeId,
    schema: &Schema,
) -> Option<TokenStream> {
    let str_conversions = generate_str_conversions(struct_def, schema);

    if has_custom_visitor {
        assert!(
            str_conversions.is_empty(),
            "Cannot convert strings in `{}`, which has a custom visitor, in `Utf8ToUtf16Converter` generator",
            struct_def.name(),
        );
    } else if !has_span_field(struct_def, span_type_id, schema) {
        // Skip types which don't have a `span: Span` field.
        // Strings in a struct without a visitor are converted by the containing struct's visitor.
        assert!(
            str_conversions.is_empty() || !struct_def.visit.has_visitor(),
            "Cannot convert strings in `{}`, which has no `span` field, in `Utf8ToUtf16Converter` generator",
            struct_def.name(),
        );
        return None;
    }

    // Generate visit method
    let ty = struct_def.ty(schema);

    let visitor_names = struct_def.visit.visitor_names.as_ref().unwrap();
    let visit_method_ident = visitor_names.visitor_ident();

    let (extra_params, extra_args): (TokenStream, TokenStream) = struct_def
        .visit
        .visit_args
        .iter()
        .map(|(arg_name, arg_type_name)| {
            let param_ident = create_ident(arg_name);
            let arg_type_ident = create_ident(arg_type_name);
            (quote!( , #param_ident: #arg_type_ident ), quote!( , #param_ident ))
        })
        .unzip();

    let body = if has_custom_visitor {
        let convert_method_ident = format_ident!("convert_{}", struct_def.snake_name());
        quote! {
            ///@ Custom implementation
            self.#convert_method_ident(it #extra_args);
        }
    } else {
        let walk_fn_ident = visitor_names.walk_ident();
        quote! {
            self.convert_offset(&mut it.span.start);
            #str_conversions
            walk_mut::#walk_fn_ident(self, it #extra_args);
            self.convert_offset(&mut it.span.end);
        }
    };

    let visitor = quote! {
        ///@@line_break
        fn #visit_method_ident(&mut self, it: &mut #ty #extra_params) {
            #body
        }
    };

    Some(visitor)
}

/// Check if struct has a `span: Span` field.
///
/// Panic if `Span` appears in any other field which is included in ESTree AST.
/// We could handle that case, but it's a bit complicated, so not implementing that until we need it.
fn has_span_field(struct_def: &StructDef, span_type_id: TypeId, schema: &Schema) -> bool {
    let mut has_span_field = false;
    for field in &struct_def.fields {
        if field.type_id == span_type_id && field.name() == "span" {
            has_span_field = true;
        } else {
            assert!(
                field.estree.skip
                    || field.type_def(schema).innermost_type(schema).id() != span_type_id,
                "Cannot handle `Span` field: `{}::{}` in `Utf8ToUtf16Converter` generator",
                struct_def.name(),
                field.name(),
            );
        }
    }
    has_span_field
}

/// Generate code to convert strings in a struct.
///
/// Includes strings in fields which are structs without a visitor of their own, recursively,
/// because `VisitMut` doesn't visit those structs.
/// Strings in types which have a visitor are converted by that type's visitor.
///
/// Skips fields which JS-side raw transfer deserializer doesn't read:
/// - Fields with `#[estree(skip)]`.
/// - Fields with `#[estree(from_span)]`, whose value JS side slices from source text.
///
/// Panics if a string is in a type which this function can't handle.
///
/// e.g. for `TemplateElement`:
///
/// ```ignore
/// self.convert_str(&mut it.value.raw);
/// if let Some(cooked) = &mut it.value.cooked {
///     self.convert_js_str(cooked);
/// }
/// ```
fn generate_str_conversions(struct_def: &StructDef, schema: &Schema) -> TokenStream {
    let mut conversions = TokenStream::new();
    collect_str_conversions(struct_def, &quote!(it), &mut conversions, schema);
    conversions
}

/// Generate code to convert strings in a struct, and append it to `conversions`.
///
/// `path` is the expression for the struct e.g. `it` or `it.value`.
///
/// See [`generate_str_conversions`].
fn collect_str_conversions(
    struct_def: &StructDef,
    path: &TokenStream,
    conversions: &mut TokenStream,
    schema: &Schema,
) {
    for field in &struct_def.fields {
        if field.estree.skip || field.estree.from_span {
            continue;
        }

        let field_ident = field.ident();
        let field_path = quote!( #path.#field_ident );
        let field_type = field.type_def(schema);
        match field_type {
            TypeDef::Primitive(primitive_def) => {
                if let Some(method_ident) = str_convert_method(primitive_def, struct_def, field) {
                    conversions.extend(quote!( self.#method_ident(&mut #field_path); ));
                }
            }
            TypeDef::Option(option_def) => {
                if let TypeDef::Primitive(primitive_def) = option_def.inner_type(schema)
                    && let Some(method_ident) = str_convert_method(primitive_def, struct_def, field)
                {
                    conversions.extend(quote! {
                        if let Some(#field_ident) = &mut #field_path {
                            self.#method_ident(#field_ident);
                        }
                    });
                } else {
                    assert_no_unvisited_str(field_type, struct_def, field, schema);
                }
            }
            TypeDef::Struct(field_struct_def) if !field_struct_def.visit.has_visitor() => {
                collect_str_conversions(field_struct_def, &field_path, conversions, schema);
            }
            _ => assert_no_unvisited_str(field_type, struct_def, field, schema),
        }
    }
}

/// Get name of `Utf8ToUtf16Converter` method to convert a string,
/// if `primitive_def` is a string type.
///
/// Panics if it's `&str`. The only `&str` field is `Program::source_text`, which is skipped.
fn str_convert_method(
    primitive_def: &PrimitiveDef,
    struct_def: &StructDef,
    field: &FieldDef,
) -> Option<Ident> {
    let method_name = match primitive_def.name() {
        "Ident" => "convert_ident",
        "Str" => "convert_str",
        "JSStr" => "convert_js_str",
        "&str" => panic!(
            "Cannot convert `&str` field `{}::{}` in `Utf8ToUtf16Converter` generator",
            struct_def.name(),
            field.name(),
        ),
        _ => return None,
    };
    Some(format_ident!("{method_name}"))
}

/// Panic if `field_type` contains a string which is not in a type with a visitor.
///
/// `collect_str_conversions` cannot generate code to convert such a string.
fn assert_no_unvisited_str(
    field_type: &TypeDef,
    struct_def: &StructDef,
    field: &FieldDef,
    schema: &Schema,
) {
    assert!(
        !contains_unvisited_str(field_type, &mut FxHashSet::default(), schema),
        "Cannot convert string in `{}::{}` in `Utf8ToUtf16Converter` generator",
        struct_def.name(),
        field.name(),
    );
}

/// Check if a type contains a string which is not in a type with a visitor.
///
/// Ignores fields which [`collect_str_conversions`] skips.
/// `visited` contains IDs of types which have already been checked, to prevent infinite recursion.
fn contains_unvisited_str(
    type_def: &TypeDef,
    visited: &mut FxHashSet<TypeId>,
    schema: &Schema,
) -> bool {
    if !visited.insert(type_def.id()) {
        return false;
    }

    match type_def {
        TypeDef::Primitive(primitive_def) => {
            matches!(primitive_def.name(), "&str" | "Str" | "Ident" | "JSStr")
        }
        TypeDef::Struct(struct_def) => {
            !struct_def.visit.has_visitor()
                && struct_def.fields.iter().any(|field| {
                    !field.estree.skip
                        && !field.estree.from_span
                        && contains_unvisited_str(field.type_def(schema), visited, schema)
                })
        }
        TypeDef::Enum(enum_def) => {
            !enum_def.visit.has_visitor()
                && enum_def.all_variants(schema).any(|variant| {
                    variant.field_type(schema).is_some_and(|field_type| {
                        contains_unvisited_str(field_type, visited, schema)
                    })
                })
        }
        TypeDef::Option(option_def) => {
            contains_unvisited_str(option_def.inner_type(schema), visited, schema)
        }
        TypeDef::Box(box_def) => {
            contains_unvisited_str(box_def.inner_type(schema), visited, schema)
        }
        TypeDef::Vec(vec_def) => {
            contains_unvisited_str(vec_def.inner_type(schema), visited, schema)
        }
        TypeDef::Cell(cell_def) => {
            contains_unvisited_str(cell_def.inner_type(schema), visited, schema)
        }
        TypeDef::Pointer(_) => false,
    }
}
