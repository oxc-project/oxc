//! Generator for `CheckPointers` impls, used in `oxc_parser` in builds with debug assertions enabled.
//!
//! `CheckPointers` checks that every pointer in the parser's output points into the arena
//! or the source text. Raw transfer relies on that.
//!
//! The trait, its impls for strings and container types (`Option`, `Box`, `Vec`, `Cell`),
//! and the check of `ModuleRecord`, are in `crates/oxc_parser/src/check_pointers.rs`.

use proc_macro2::TokenStream;
use quote::quote;

use crate::{
    Codegen, Generator, PARSER_CRATE_PATH,
    output::{Output, output_path},
    schema::{Def, EnumDef, PrimitiveDef, Schema, StructDef, TypeDef, TypeId, Visibility},
};

use super::define_generator;

/// Types which `CheckPointers` impls are generated for, along with all the types they contain
/// which need an impl.
///
/// - `Program` is the root of the AST.
/// - `ModuleRecord` is not an AST type, and `check_pointers.rs` checks it by hand.
///   The other types are the ones it contains which need impls.
const ROOT_TYPE_NAMES: [&str; 5] =
    ["Program", "ImportEntry", "ExportEntry", "DynamicImport", "Span"];

/// Crate which the regex AST types are in.
///
/// `oxc_parser` only depends on it if `regular_expression` feature is enabled.
const REGEX_CRATE_NAME: &str = "oxc_regular_expression";

/// Generator for `CheckPointers` impls.
pub struct CheckPointersGenerator;

define_generator!(CheckPointersGenerator);

impl Generator for CheckPointersGenerator {
    /// Generate `CheckPointers` impls for all types the parser produces.
    fn generate(&self, schema: &Schema, _codegen: &Codegen) -> Output {
        Output::Rust {
            path: output_path(PARSER_CRATE_PATH, "check_pointers.rs"),
            tokens: generate(schema),
        }
    }
}

/// Generate `CheckPointers` impls.
///
/// Impls are generated for structs, enums, and primitives other than strings.
/// Fields and enum variants which contain no pointers are not checked.
/// Types which contain no pointers get an impl which does nothing, for use as elements of `Vec`s.
///
/// Impls for regex AST types, and checks of fields which contain them, are only compiled
/// if `regular_expression` feature is enabled.
///
/// Generated code:
///
/// ```ignore
/// impl CheckPointers for StringLiteral<'_> {
///     fn check_pointers(&self, checker: &PointerChecker) {
///         self.value.check_pointers(checker);
///         self.raw.check_pointers(checker);
///     }
/// }
///
/// impl CheckPointers for Span {
///     fn check_pointers(&self, _checker: &PointerChecker) {}
/// }
/// ```
///
/// # Panics
///
/// Panics if a type needs an impl, and the generator cannot generate one.
/// That's if it contains a type which the generator doesn't know whether contains pointers
/// (e.g. a primitive it doesn't know), or a struct field containing pointers is not public.
fn generate(schema: &Schema) -> TokenStream {
    let mut state = State::new(schema);
    for type_name in ROOT_TYPE_NAMES {
        state.require_impl(schema.type_names[type_name]);
    }

    let impls = schema.types.iter().filter_map(|type_def| {
        if !state.requires_impl[type_def.id().index()] {
            return None;
        }

        let body = match type_def {
            TypeDef::Struct(struct_def) => generate_struct_body(struct_def, &mut state),
            TypeDef::Enum(enum_def) => generate_enum_body(enum_def, &mut state),
            TypeDef::Primitive(primitive_def) => {
                // Strings' impls are in `check_pointers.rs`
                if primitive_contains_pointers(primitive_def) {
                    return None;
                }
                quote!()
            }
            // Containers' impls are in `check_pointers.rs`
            TypeDef::Option(_) | TypeDef::Row(_) | TypeDef::Vec(_) | TypeDef::Cell(_) => {
                return None;
            }
            TypeDef::Pointer(_) => unreachable!("`require_impl` panics for pointers"),
        };

        let checker_ident = if body.is_empty() { quote!(_checker) } else { quote!(checker) };
        let cfg_attr = if state.is_regex_type(type_def.id()) {
            quote!( #[cfg(feature = "regular_expression")] )
        } else {
            quote!()
        };

        let ty = type_def.ty_anon(schema);
        Some(quote! {
            ///@@line_break
            #cfg_attr
            impl CheckPointers for #ty {
                fn check_pointers(&self, #checker_ident: &PointerChecker) {
                    #body
                }
            }
        })
    });

    quote! {
        #![expect(clippy::match_same_arms)]

        ///@@line_break
        use oxc_ast::ast::*;
        #[cfg(feature = "regular_expression")]
        use oxc_regular_expression::ast::*;
        use oxc_syntax::module_record::*;

        ///@@line_break
        use crate::check_pointers::{CheckPointers, PointerChecker};

        #(#impls)*
    }
}

/// Generate body of `check_pointers` method for a struct.
///
/// Checks every field which contains pointers.
///
/// Generated code:
///
/// ```ignore
/// self.value.check_pointers(checker);
/// self.raw.check_pointers(checker);
/// ```
fn generate_struct_body(struct_def: &StructDef, state: &mut State) -> TokenStream {
    let checks = struct_def.fields.iter().filter_map(|field| {
        if !state.contains_pointers(field.type_id) {
            return None;
        }

        assert!(
            field.visibility == Visibility::Public,
            "`CheckPointers` cannot check field `{}::{}`. It contains pointers, but is not public.",
            struct_def.name(),
            field.name(),
        );

        if matches!(struct_def.name(), "BinaryExpression" | "LogicalExpression")
            && field.name() == "left"
        {
            return Some(quote!(checker.check_binary_chain(&self.left);));
        }

        let cfg_attr = state.cfg_attr_for_field(struct_def.id, field.type_id);
        let field_ident = field.ident();
        Some(quote! {
            #cfg_attr
            self.#field_ident.check_pointers(checker);
        })
    });

    quote!( #(#checks)* )
}

/// Generate body of `check_pointers` method for an enum.
///
/// Checks the field of every variant which contains pointers.
/// Other variants are listed explicitly in a final arm which does nothing.
/// Uses `if let` if only 1 variant needs checking.
/// Returns an empty body if no variant contains pointers.
///
/// Generated code:
///
/// ```ignore
/// match self {
///     Self::StringLiteral(it) => it.check_pointers(checker),
///     Self::TemplateLiteral(it) => it.check_pointers(checker),
///     Self::BooleanLiteral(_) | Self::NullLiteral(_) => {}
/// }
///
/// if let Self::Name(it) = self {
///     it.check_pointers(checker);
/// }
/// ```
fn generate_enum_body(enum_def: &EnumDef, state: &mut State) -> TokenStream {
    let schema = state.schema;

    let mut checked_variant_idents = vec![];
    let mut skipped_patterns = vec![];
    for variant in enum_def.all_variants(schema) {
        let variant_ident = variant.ident();
        match variant.field_type_id {
            Some(field_type_id) if state.contains_pointers(field_type_id) => {
                assert!(
                    state.cfg_attr_for_field(enum_def.id, field_type_id).is_empty(),
                    "`CheckPointers` does not support enum variants containing regex AST types: `{}::{}`",
                    enum_def.name(),
                    variant.name(),
                );
                checked_variant_idents.push(variant_ident);
            }
            Some(_) => skipped_patterns.push(quote!( Self::#variant_ident(_) )),
            None => skipped_patterns.push(quote!( Self::#variant_ident )),
        }
    }

    match checked_variant_idents.as_slice() {
        [] => quote!(),
        [variant_ident] if !skipped_patterns.is_empty() => quote! {
            if let Self::#variant_ident(it) = self {
                it.check_pointers(checker);
            }
        },
        _ => {
            let skipped_arm = if skipped_patterns.is_empty() {
                quote!()
            } else {
                quote!( #(#skipped_patterns)|* => {} )
            };

            quote! {
                match self {
                    #(Self::#checked_variant_idents(it) => it.check_pointers(checker),)*
                    #skipped_arm
                }
            }
        }
    }
}

/// Get if a primitive contains pointers which need checking.
///
/// `NodeIdCounter` contains a pointer, but it does not need checking.
/// It can only be created by allocating its `Cell` in an arena, so it cannot point anywhere else.
/// Raw transfer does not read it either.
///
/// # Panics
///
/// Panics if primitive is not known.
fn primitive_contains_pointers(primitive_def: &PrimitiveDef) -> bool {
    match primitive_def.name() {
        "&str" | "Str" | "Ident" | "JSStr" => true,
        "bool" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64"
        | "i128" | "isize" | "f32" | "f64" | "PointerAlign" | "NodeIdCounter" => false,
        name if name.starts_with("NonZero") => false,
        name if name.starts_with("Atomic") && name != "AtomicPtr" => false,
        name => panic!("`CheckPointers` does not know if primitive `{name}` contains pointers"),
    }
}

/// State of the generator.
struct State<'s> {
    /// Schema
    schema: &'s Schema,
    /// Whether each type contains pointers. Indexed by [`TypeId`].
    contains_pointers: Vec<Option<ContainsPointers>>,
    /// Whether each type needs a `CheckPointers` impl. Indexed by [`TypeId`].
    requires_impl: Vec<bool>,
}

/// Whether a type contains pointers.
#[derive(Clone, Copy)]
enum ContainsPointers {
    /// Being calculated
    InProgress,
    /// Calculated
    Done(bool),
}

impl<'s> State<'s> {
    /// Create [`State`].
    fn new(schema: &'s Schema) -> Self {
        let type_count = schema.types.len();
        Self {
            schema,
            contains_pointers: vec![None; type_count],
            requires_impl: vec![false; type_count],
        }
    }

    /// Record that a type needs a `CheckPointers` impl,
    /// along with all types which its impl calls `check_pointers` on.
    ///
    /// # Panics
    ///
    /// Panics if the type is a pointer, or contains one.
    fn require_impl(&mut self, type_id: TypeId) {
        let schema = self.schema;

        let requires_impl = &mut self.requires_impl[type_id.index()];
        if *requires_impl {
            return;
        }
        *requires_impl = true;

        match &schema.types[type_id] {
            TypeDef::Struct(struct_def) => {
                for field in &struct_def.fields {
                    if self.contains_pointers(field.type_id) {
                        self.require_impl(field.type_id);
                    }
                }
            }
            TypeDef::Enum(enum_def) => {
                for variant in enum_def.all_variants(schema) {
                    if let Some(field_type_id) = variant.field_type_id
                        && self.contains_pointers(field_type_id)
                    {
                        self.require_impl(field_type_id);
                    }
                }
            }
            TypeDef::Option(option_def) => self.require_impl(option_def.inner_type_id),
            TypeDef::Row(row_def) => self.require_impl(row_def.inner_type_id),
            TypeDef::Vec(vec_def) => self.require_impl(vec_def.inner_type_id),
            TypeDef::Cell(cell_def) => self.require_impl(cell_def.inner_type_id),
            TypeDef::Primitive(primitive_def) => {
                // Panics if primitive is unknown
                primitive_contains_pointers(primitive_def);
            }
            TypeDef::Pointer(pointer_def) => {
                panic!("`CheckPointers` cannot check pointer type `{}`", pointer_def.name());
            }
        }
    }

    /// Get if a type contains pointers.
    ///
    /// `Box`es and `Vec`s are pointers. Strings contain pointers.
    ///
    /// # Panics
    ///
    /// Panics if the type is a pointer, or contains one, or contains a primitive which is not known.
    fn contains_pointers(&mut self, type_id: TypeId) -> bool {
        let schema = self.schema;

        match self.contains_pointers[type_id.index()] {
            Some(ContainsPointers::Done(contains_pointers)) => return contains_pointers,
            Some(ContainsPointers::InProgress) => {
                // Only possible for a type which contains itself without a `Box` or `Vec`,
                // which Rust does not allow
                panic!("Type `{}` contains itself", schema.types[type_id].name());
            }
            None => {}
        }

        self.contains_pointers[type_id.index()] = Some(ContainsPointers::InProgress);

        let contains_pointers = match &schema.types[type_id] {
            TypeDef::Struct(struct_def) => {
                struct_def.fields.iter().any(|field| self.contains_pointers(field.type_id))
            }
            TypeDef::Enum(enum_def) => enum_def.all_variants(schema).any(|variant| {
                variant.field_type_id.is_some_and(|type_id| self.contains_pointers(type_id))
            }),
            TypeDef::Row(_) | TypeDef::Vec(_) => true,
            TypeDef::Option(option_def) => self.contains_pointers(option_def.inner_type_id),
            TypeDef::Cell(cell_def) => self.contains_pointers(cell_def.inner_type_id),
            TypeDef::Primitive(primitive_def) => primitive_contains_pointers(primitive_def),
            TypeDef::Pointer(pointer_def) => {
                panic!("`CheckPointers` cannot check pointer type `{}`", pointer_def.name());
            }
        };

        self.contains_pointers[type_id.index()] = Some(ContainsPointers::Done(contains_pointers));

        contains_pointers
    }

    /// Get if a type is a struct or enum defined in the regex crate.
    fn is_regex_type(&self, type_id: TypeId) -> bool {
        let schema = self.schema;
        let krate = match &schema.types[type_id] {
            TypeDef::Struct(struct_def) => struct_def.file(schema).krate(),
            TypeDef::Enum(enum_def) => enum_def.file(schema).krate(),
            _ => return false,
        };
        krate == REGEX_CRATE_NAME
    }

    /// Get `#[cfg]` attribute for checking a field of a struct or enum.
    ///
    /// If the field's type is a regex AST type, or a container (`Option`, `Box`, `Vec`, `Cell`)
    /// of one, the check must only be compiled if `regular_expression` feature is enabled.
    /// That's not needed if the struct or enum is itself a regex AST type,
    /// because its whole impl is only compiled if the feature is enabled.
    fn cfg_attr_for_field(&self, parent_type_id: TypeId, field_type_id: TypeId) -> TokenStream {
        if self.is_regex_type(parent_type_id) {
            return quote!();
        }

        let innermost_type_id = self.schema.types[field_type_id].innermost_type(self.schema).id();
        if self.is_regex_type(innermost_type_id) {
            quote!( #[cfg(feature = "regular_expression")] )
        } else {
            quote!()
        }
    }
}
