//! Generator for raw transfer lazy deserializer and visitor.

use std::{borrow::Cow, fmt::Debug, str};

use lazy_regex::{Captures, Lazy, Regex, lazy_regex};

use oxc_index::{IndexVec, index_vec};

use crate::{
    Generator, NAPI_PARSER_PACKAGE_PATH,
    codegen::{Codegen, DeriveId},
    derives::estree::{
        get_fieldless_variant_value, get_struct_field_name, should_skip_enum_variant,
        should_skip_field,
    },
    output::Output,
    schema::{
        CellDef, Def, EnumDef, FieldDef, MetaType, OptionDef, PointerDef, PrimitiveDef, RowDef,
        Schema, StructDef, TypeDef, TypeId, VecDef,
        extensions::layout::{GetLayout, GetOffset},
    },
    utils::{format_cow, upper_case_first, write_it},
};

use super::define_generator;
use super::raw_transfer::{
    VEC_LEN_FIELD_OFFSET, VEC_PTR_FIELD_OFFSET, WTF8_DESERIALIZER_BODY, pos_offset,
    pos_offset_shift, pos32_offset, should_skip_innermost_type,
};

/// Generator for raw transfer lazy deserializer and visitor.
pub struct RawTransferLazyGenerator;

define_generator!(RawTransferLazyGenerator);

impl Generator for RawTransferLazyGenerator {
    fn generate_many(&self, schema: &Schema, codegen: &Codegen) -> Vec<Output> {
        let (constructors, walkers, node_type_ids_map) = generate(schema, codegen);

        vec![
            Output::Javascript {
                path: format!("{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/lazy/constructors.js"),
                code: constructors,
            },
            Output::Javascript {
                path: format!("{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/lazy/walk.js"),
                code: walkers,
            },
            Output::Javascript {
                path: format!("{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/lazy/type_ids.js"),
                code: node_type_ids_map,
            },
        ]
    }
}

/// Generated code and other state.
struct State {
    /// Code for constructors
    constructors: String,
    /// Code for walkers
    walkers: String,
    /// Code for constructor class names which are used in walkers
    walked_constructor_names: String,
    /// Code for mapping from struct name to ID
    leaf_node_type_ids_map: String,
    /// Code for mapping from struct name to ID
    non_leaf_node_type_ids_map: String,
    /// Next node type ID for leaf nodes
    next_leaf_node_type_id: u32,
    /// Next node type ID for non-leaf nodes
    next_non_leaf_node_type_id: u32,
}

/// Generate construct and walk functions for all types.
fn generate(
    schema: &Schema,
    codegen: &Codegen,
) -> (/* constructors */ String, /* walkers */ String, /* node type IDs map */ String) {
    let estree_derive_id = codegen.get_derive_id_by_name("ESTree");
    let span_type_id = schema.type_names["Span"];

    // Find any structs which are positioned at offset 0 in another struct.
    // Their position cannot be used as a cache key as the parent and the child
    // both have same memory address.
    // Calculate an offset to add to position which will be unique across all AST nodes.
    let cache_key_offsets = CacheKeyOffsets::calculate(estree_derive_id, span_type_id, schema);

    // Initialize structure for determining if types need local cache. Used in `generate_struct`.
    let mut local_cache_types = LocalCacheTypes::new(schema);

    // Determine which types are walked
    // (not including types which aren't part of AST e.g. `Error`, and AST types which aren't visited).
    let (walk_statuses, leaf_nodes_count) = WalkStatuses::calculate(estree_derive_id, schema);

    // Generate code
    let mut state = State {
        constructors: String::new(),
        walkers: String::new(),
        walked_constructor_names: String::new(),
        leaf_node_type_ids_map: String::new(),
        non_leaf_node_type_ids_map: String::new(),
        next_leaf_node_type_id: 0,
        next_non_leaf_node_type_id: leaf_nodes_count,
    };

    let span_struct_def = schema.struct_def(span_type_id);
    let i32_primitive_def = schema.type_by_name("i32").as_primitive().unwrap();

    for type_def in &schema.types {
        let is_walked = walk_statuses[type_def.id()] == WalkStatus::Walk;

        match type_def {
            TypeDef::Struct(struct_def) => {
                generate_struct(
                    struct_def,
                    &mut state,
                    &cache_key_offsets,
                    &mut local_cache_types,
                    is_walked,
                    &walk_statuses,
                    estree_derive_id,
                    span_struct_def,
                    i32_primitive_def,
                    schema,
                );
            }
            TypeDef::Enum(enum_def) => {
                generate_enum(
                    enum_def,
                    &mut state,
                    is_walked,
                    &walk_statuses,
                    estree_derive_id,
                    schema,
                );
            }
            TypeDef::Primitive(primitive_def) => {
                generate_primitive(primitive_def, &mut state, schema);
            }
            TypeDef::Option(option_def) => {
                generate_option(option_def, &mut state, is_walked, estree_derive_id, schema);
            }
            TypeDef::Row(row_def) => {
                generate_box(row_def, &mut state, is_walked, estree_derive_id, schema);
            }
            TypeDef::Vec(vec_def) => {
                generate_vec(vec_def, &mut state, is_walked, estree_derive_id, schema);
            }
            TypeDef::Cell(_cell_def) => {
                // No constructor for `Cell`s - use inner type's constructor
            }
            TypeDef::Pointer(pointer_def) => {
                let inner = pointer_def.inner_type(schema);
                if !should_skip_innermost_type(inner, estree_derive_id, schema) {
                    let name = pointer_def.constructor_name(schema);
                    let target = inner.constructor_name(schema);
                    write_it!(
                        state.constructors,
                        "function {name}(pos, ast) {{
                        return {target}(ast.buffer.int32[pos >> 2], ast);
                    }}"
                    );
                }
                if is_walked {
                    let name = pointer_def.walk_name(schema);
                    let target = inner.walk_name(schema);
                    write_it!(
                        state.walkers,
                        "function {name}(pos, ast, visitors) {{
                        return {target}(ast.buffer.int32[pos >> 2], ast, visitors);
                    }}"
                    );
                }
            }
        }
    }

    // Generate file containing constructors
    let constructors = &state.constructors;
    #[rustfmt::skip]
    let constructors = format!("
        import {{ constructorError, TOKEN }} from '../../raw-transfer/lazy-common.js';
        import {{ NodeArray }} from '../../raw-transfer/node-array.js';

        const textDecoder = new TextDecoder('utf-8', {{ ignoreBOM: true }}),
            decodeStr = textDecoder.decode.bind(textDecoder),
            {{ fromCodePoint }} = String,
            inspectSymbol = Symbol.for('nodejs.util.inspect.custom');

        {constructors}
    ");

    // Generate file containing walk functions
    let walkers = &state.walkers;
    let walked_constructor_names = &state.walked_constructor_names;
    #[rustfmt::skip]
    let walkers = format!("
        import {{ {walked_constructor_names} }} from './constructors.js';

        export {{ walkProgram }};

        {walkers}
    ");

    // Generate file containing mapping from type names to node type IDs
    assert_eq!(state.next_leaf_node_type_id, leaf_nodes_count);

    let nodes_count = state.next_non_leaf_node_type_id;
    let leaf_node_type_ids_map = &state.leaf_node_type_ids_map;
    let non_leaf_node_type_ids_map = &state.non_leaf_node_type_ids_map;
    #[rustfmt::skip]
    let node_type_ids_map = format!("
        // Mapping from node type name to node type ID
        export const NODE_TYPE_IDS_MAP = new Map([
            // Leaf nodes
            {leaf_node_type_ids_map}// Non-leaf nodes
            {non_leaf_node_type_ids_map}
        ]);

        export const NODE_TYPES_COUNT = {nodes_count};
        export const LEAF_NODE_TYPES_COUNT = {leaf_nodes_count};
    ");

    (constructors, walkers, node_type_ids_map)
}

/// Structure for calculating which types need walk functions.
struct WalkStatuses<'s> {
    statuses: IndexVec<TypeId, WalkStatus>,
    leaf_nodes_count: u32,
    estree_derive_id: DeriveId,
    schema: &'s Schema,
}

/// Enum describing whether a type needs a walk function.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WalkStatus {
    NoWalk,
    Walk,
    Uncalculated,
}

impl<'s> WalkStatuses<'s> {
    /// Calculate whether types need walk functions.
    ///
    /// Performs a recursive walk through the dependencies of types, starting from `Program`.
    /// For each type, determine if it needs a walk function.
    ///
    /// * Structs needs a walk function if either:
    ///   1. It is an AST node i.e. has a `type` field. or
    ///   2. One of it's fields needs to be walked.
    /// * Enums need a walk function if any variant needs to be walked.
    /// * Primitives are never walked.
    /// * Container types (`Box`, `Vec`, `Cell`) need a walk function if their contained type is walked.
    ///
    /// Return an `IndexVec` keyed by `TypeId`. Each type in AST has status `Walk` or `NoWalk`.
    /// Types which are not part of the AST (e.g. `Error`) are not visited and have status `Uncalculated`.
    ///
    /// Also calculate the number of leaf nodes i.e. nodes which don't have any children which are walked
    /// e.g. `IdentifierReference`, `StringLiteral`.
    fn calculate(
        estree_derive_id: DeriveId,
        schema: &'s Schema,
    ) -> (/* walk statuses */ IndexVec<TypeId, WalkStatus>, /* leaf nodes count */ u32) {
        let statuses = index_vec![WalkStatus::Uncalculated; schema.types.len()];

        let mut statuses = Self { statuses, leaf_nodes_count: 0, estree_derive_id, schema };

        let program_type = schema.type_by_name("Program");
        statuses.is_walked(program_type);

        (statuses.statuses, statuses.leaf_nodes_count)
    }

    fn is_walked(&mut self, type_def: &TypeDef) -> bool {
        let type_id = type_def.id();
        let status = self.statuses[type_id];
        if status != WalkStatus::Uncalculated {
            return status == WalkStatus::Walk;
        }

        let is_walked = match type_def {
            TypeDef::Struct(struct_def) => self.struct_is_walked(struct_def),
            TypeDef::Enum(enum_def) => self.enum_is_walked(enum_def),
            TypeDef::Primitive(_) => false,
            TypeDef::Option(option_def) => self.is_walked(option_def.inner_type(self.schema)),
            TypeDef::Row(row_def) => self.is_walked(row_def.inner_type(self.schema)),
            TypeDef::Vec(vec_def) => self.is_walked(vec_def.inner_type(self.schema)),
            TypeDef::Cell(cell_def) => self.is_walked(cell_def.inner_type(self.schema)),
            TypeDef::Pointer(pointer_def) => self.is_walked(pointer_def.inner_type(self.schema)),
        };

        self.statuses[type_id] = if is_walked { WalkStatus::Walk } else { WalkStatus::NoWalk };

        is_walked
    }

    fn struct_is_walked(&mut self, struct_def: &StructDef) -> bool {
        // Structs which have no class can't be passed to visitors, but can be walked through
        // to reach their fields. These are structs which are:
        // * Marked `#[estree(skip)]` (e.g. `ClassHeritage`).
        // * Not ESTree at all, but visited by Rust's `Visit` (e.g. `FormalParameterRest`).
        let is_intermediary = if struct_def.generates_derive(self.estree_derive_id) {
            assert!(
                !struct_def.estree.skip || struct_def.estree.no_type,
                "Struct `{}` is `#[estree(skip)]` but is reachable from walked fields. \
                It must also be `#[estree(no_type)]`, because it has no class to pass to visitors.",
                struct_def.name()
            );
            struct_def.estree.skip
        } else if struct_def.visit.has_visitor() {
            true
        } else {
            return false;
        };

        let mut has_type_field = !is_intermediary && !struct_def.estree.no_type;
        if has_type_field {
            // Set status early to avoid infinite loop
            self.statuses[struct_def.id()] = WalkStatus::Walk;
        }

        let mut has_walked_field = false;
        for field in &struct_def.fields {
            if field.name() == "type" && !is_intermediary {
                if !has_type_field {
                    has_type_field = true;
                    self.statuses[struct_def.id()] = WalkStatus::Walk;
                }
            } else if is_walked_field(field, self.schema) {
                has_walked_field |= self.is_walked(field.type_def(self.schema));
            }
        }

        if has_walked_field {
            true
        } else if has_type_field {
            self.leaf_nodes_count += 1;
            true
        } else {
            false
        }
    }

    fn enum_is_walked(&mut self, enum_def: &EnumDef) -> bool {
        // Enums which are not ESTree, but are visited by Rust's `Visit`, can be walked through
        if !enum_def.generates_derive(self.estree_derive_id) && !enum_def.visit.has_visitor() {
            return false;
        }

        let mut is_walked = false;
        for variant in enum_def.all_variants(self.schema) {
            if let Some(variant_type) = variant.field_type(self.schema) {
                is_walked |= self.is_walked(variant_type);
            }
        }
        is_walked
    }
}

/// Sentinel value for a cache key offset which has not been calculated yet
const UNCALCULATED: u8 = u8::MAX;

/// Structure for calculating cache key offsets.
struct CacheKeyOffsets<'s> {
    offsets: IndexVec<TypeId, u8>,
    estree_derive_id: DeriveId,
    span_type_id: TypeId,
    schema: &'s Schema,
}

impl<'s> CacheKeyOffsets<'s> {
    /// Calculate cache key offsets for all structs in AST.
    fn calculate(
        estree_derive_id: DeriveId,
        span_type_id: TypeId,
        schema: &'s Schema,
    ) -> IndexVec<TypeId, u8> {
        // Create mapping from `TypeId` to cache key offset.
        // Set as `UNCALCULATED` for all structs which are in JS-side AST.
        let mut offsets = schema
            .types
            .iter()
            .map(|type_def| {
                if let TypeDef::Struct(struct_def) = type_def
                    && struct_def.generates_derive(estree_derive_id)
                {
                    UNCALCULATED
                } else {
                    0
                }
            })
            .collect::<IndexVec<TypeId, u8>>();

        // `Span` is a special case. It is a struct, but it is not cached.
        // Set cache key offset for `Span` to 0, so it doesn't have to be checked over and over.
        offsets[span_type_id] = 0;

        // Calculate cache key offset for all structs
        let mut cache_key_offsets = Self { offsets, estree_derive_id, span_type_id, schema };

        for struct_def in schema.structs() {
            if struct_def.generates_derive(estree_derive_id) {
                cache_key_offsets.calculate_struct_key_offset(struct_def);
            }
        }

        cache_key_offsets.offsets
    }

    /// Calculate cache key offset for a struct.
    fn calculate_struct_key_offset(&mut self, struct_def: &StructDef) -> u32 {
        // Return already calculated offset
        let offset = self.offsets[struct_def.id()];
        if offset != UNCALCULATED {
            return u32::from(offset);
        }

        let offset = if struct_def.id() == self.span_type_id {
            // `Span` is a special case. It is a struct, but it is not cached,
            // so all offsets within a `Span` are available.
            0
        } else {
            // Use first offset which is available
            let mut found_offset = None;
            for offset in 0..struct_def.layout_64().size {
                if self.is_available_offset_for_struct(struct_def, offset) {
                    found_offset = Some(offset);
                    break;
                }
            }

            found_offset.unwrap_or_else(|| {
                panic!("Cannot find a unique cache key offset for `{}`", struct_def.name())
            })
        };

        assert!(
            offset < u32::from(UNCALCULATED),
            "Cache key offset out of range for `{}`",
            struct_def.name()
        );

        self.offsets[struct_def.id()] = u8::try_from(offset).unwrap();

        offset
    }

    /// Check if a cache key offset is available for a struct.
    fn is_available_offset_for_struct(&mut self, struct_def: &StructDef, offset: u32) -> bool {
        for field in &struct_def.fields {
            if offset >= field.offset_64() {
                let offset_within_field = offset - field.offset_64();
                let field_type = field.type_def(self.schema);
                if offset_within_field < field_type.layout_64().size {
                    return self.is_available_offset(field_type, offset_within_field);
                }
            }
        }

        // Offsets within padding are available
        true
    }

    /// Check if a cache key offset is available for a type.
    fn is_available_offset(&mut self, type_def: &TypeDef, offset: u32) -> bool {
        #[expect(clippy::match_same_arms)]
        match type_def {
            // Any offset within a field depends on type of the field.
            // Offsets within padding are available.
            TypeDef::Struct(struct_def) => {
                // `Span` is a special case.
                // It is a struct, but it is not cached, so all offsets within a `Span` are available.
                if struct_def.id() == self.span_type_id {
                    return true;
                }

                // If struct is not included in JS-side AST, all offsets are available
                if !struct_def.generates_derive(self.estree_derive_id) {
                    return true;
                }

                let key_offset = self.calculate_struct_key_offset(struct_def);
                if offset == key_offset {
                    return false;
                }

                self.is_available_offset_for_struct(struct_def, offset)
            }
            // Enums are always `#[repr(C)]`, so always have a discriminant.
            // Any offset before payload is available.
            // An offset within the payload depends on type of the payload.
            // Some variants may have padding after them.
            TypeDef::Enum(enum_def) => {
                if enum_def.is_fieldless() {
                    return true;
                }
                let payload_offset = enum_def.layout_64().align;
                if offset < payload_offset {
                    return true;
                }

                let offset_within_variant = offset - payload_offset;
                enum_def.all_variants(self.schema).all(|variants| {
                    variants.field_type(self.schema).is_none_or(|variant_type| {
                        let is_in_padding_after_payload =
                            offset_within_variant >= variant_type.layout_64().size;
                        is_in_padding_after_payload
                            || self.is_available_offset(variant_type, offset_within_variant)
                    })
                })
            }
            // `Option` may or may not have a separate discriminant before the payload.
            // Any offset before payload is available.
            // Offsets inside payload depend on type of the payload.
            // There cannot be padding after the payload.
            TypeDef::Option(option_def) => {
                let inner_type = option_def.inner_type(self.schema);
                let layout = option_def.layout_64();
                let inner_layout = inner_type.layout_64();
                let payload_offset =
                    if layout.size == inner_layout.size { 0 } else { layout.align };
                if offset < payload_offset {
                    return true;
                }
                self.is_available_offset(inner_type, offset - payload_offset)
            }
            // `Cell` has same layout as its payload
            TypeDef::Cell(cell_def) => {
                self.is_available_offset(cell_def.inner_type(self.schema), offset)
            }
            // Primitives don't contain structs, so all offsets are available
            TypeDef::Primitive(_) => true,
            // `Box`, `Vec`, and pointers store payload in a separate allocation, so all offsets are available
            TypeDef::Row(_) | TypeDef::Vec(_) | TypeDef::Pointer(_) => true,
        }
    }
}

/// Structure for determining if value of a node's field needs to be cached locally in the node object.
///
/// Purpose of caching is:
/// 1. Ensure getting property of a node produces same object each time its accessed.
/// 2. Avoid deserializing strings more than once, because it's expensive.
///
/// AST nodes (structs) are cached globally in `nodes` `Map`, so don't need to also be cached locally.
///
/// `Vec`s need to be cached, to ensure repeat accesses get same array.
/// But `Vec`s don't need to be stored in global cache, because they can only be reached via parent node.
/// So we cache them locally as properties of the node, as that's cheaper - local object property lookup
/// vs hashmap lookup for global cache.
///
/// Strings don't need to be cached for purpose of object equivalence, but we cache them
/// because deserializing strings is expensive.
/// They can also be cached locally.
///
/// This could just be a free function, but it's fairly expensive to calculate if a type needs caching
/// or not (especially enums). So once we calculate if a type needs caching, store the result
/// in an `IndexVec`. The next time, use the result which was already calculated.
///
/// TODO: Even though AST nodes are cached at global level, it may be more performant to also
/// cache them locally, because local cache is cheaper to access.
struct LocalCacheTypes<'s> {
    state: IndexVec<TypeId, ShouldHaveLocalCache>,
    schema: &'s Schema,
}

#[derive(Clone, Copy)]
enum ShouldHaveLocalCache {
    False,
    True,
    Uncalculated,
}

impl<'s> LocalCacheTypes<'s> {
    fn new(schema: &'s Schema) -> Self {
        Self { state: index_vec![ShouldHaveLocalCache::Uncalculated; schema.types.len()], schema }
    }

    /// Determine if a type should be cached locally.
    /// `true` if type is a `Vec` or a string.
    ///
    /// Containers (`Box`, `Option`, `Cell`) containing a `Vec` or string are also cached.
    /// e.g. `Option<Vec>`, `Option<&str>`, `Option<Box<Vec>>`.
    ///
    /// Enums need to be cached if any variant is a `Vec` or a string (or an `Option<Vec>` etc).
    fn needs_cached_prop(&mut self, type_def: &TypeDef) -> bool {
        let type_id = type_def.id();
        match self.state[type_id] {
            ShouldHaveLocalCache::False => return false,
            ShouldHaveLocalCache::True => return true,
            ShouldHaveLocalCache::Uncalculated => {}
        }

        let should_cache = match type_def {
            TypeDef::Struct(_) => false,
            TypeDef::Enum(enum_def) => {
                if enum_def.is_fieldless() {
                    false
                } else {
                    enum_def.all_variants(self.schema).any(|variant| {
                        variant
                            .field_type(self.schema)
                            .is_some_and(|field_type| self.needs_cached_prop(field_type))
                    })
                }
            }
            TypeDef::Primitive(primitive_def) => {
                matches!(primitive_def.name(), "&str" | "Str" | "JSStr" | "Ident")
            }
            TypeDef::Vec(_) => true,
            TypeDef::Option(option_def) => {
                self.needs_cached_prop(option_def.inner_type(self.schema))
            }
            TypeDef::Row(row_def) => self.needs_cached_prop(row_def.inner_type(self.schema)),
            TypeDef::Cell(cell_def) => self.needs_cached_prop(cell_def.inner_type(self.schema)),
            TypeDef::Pointer(pointer_def) => {
                self.needs_cached_prop(pointer_def.inner_type(self.schema))
            }
        };

        self.state[type_id] =
            if should_cache { ShouldHaveLocalCache::True } else { ShouldHaveLocalCache::False };

        should_cache
    }
}

/// Generate class and walk function for a struct.
fn generate_struct(
    struct_def: &StructDef,
    state: &mut State,
    cache_key_offsets: &IndexVec<TypeId, u8>,
    local_cache_types: &mut LocalCacheTypes,
    is_walked: bool,
    walk_statuses: &IndexVec<TypeId, WalkStatus>,
    estree_derive_id: DeriveId,
    span_struct_def: &StructDef,
    i32_primitive_def: &PrimitiveDef,
    schema: &Schema,
) {
    let is_estree = struct_def.generates_derive(estree_derive_id);
    if !is_estree && !is_walked {
        return;
    }

    // Walk fields in source order.
    // Only walk fields which need to be walked themselves.
    let mut walk_stmts = String::new();
    for field in &struct_def.fields {
        let field_type = field.type_def(schema);
        if is_walked_field(field, schema) && walk_statuses[field_type.id()] == WalkStatus::Walk {
            let inner_walk_fn_name = field_type.walk_name(schema);
            let pos = pos_offset(field.offset_64());
            write_it!(walk_stmts, "{inner_walk_fn_name}({pos}, ast, visitors);\n");
        }
    }

    // Structs which are not in ESTree AST don't get a class.
    // But they may need a walk function, to walk their fields
    // (e.g. `ClassHeritage` which is `#[estree(skip)]`, or `FormalParameterRest` which is not ESTree).
    // `WalkStatuses` ensures these are never visitable nodes.
    if !is_estree || struct_def.estree.skip {
        if is_walked {
            let walk_fn_name = struct_def.walk_name(schema);
            #[rustfmt::skip]
            write_it!(state.walkers, "
                function {walk_fn_name}(pos, ast, visitors) {{
                    {walk_stmts}
                }}
            ");
        }
        return;
    }

    let struct_name = struct_def.name();
    let is_span = struct_def.id() == span_struct_def.id();

    let mut getters = String::new();
    let mut to_json = String::new();
    let mut extra_props = String::new();

    // `oxc_ast_tools` sees a `bitflags!` type as a tuple struct e.g. `struct RegExpFlags(u8)`.
    // That field isn't in ESTree AST, so don't generate a getter for it.
    let fields: &[FieldDef] = if struct_def.is_bitflags { &[] } else { &struct_def.fields };

    let mut has_type_field = false;
    for field in fields {
        if should_skip_field(field, schema) {
            continue;
        }

        let field_name = get_struct_field_name(field);

        // TODO: Don't hard-code this
        if field.type_def(schema).innermost_type(schema).id() == span_struct_def.id
            && field_name == "span"
        {
            for span_field in &span_struct_def.fields {
                if span_field.name() == "_align" {
                    continue;
                }

                let span_field_name = get_struct_field_name(span_field);
                // `Span`'s `start` and `end` can be loaded as `i32`s
                let value_construct_fn_name = i32_primitive_def.constructor_name(schema);
                let pos = if field.type_def(schema).is_row() {
                    let index = internal_pos_offset(field.offset_64());
                    format!(
                        "internal.ast.rowPos(internal.ast.buffer.int32[({index}) >> 2]) + {}",
                        span_field.offset_64()
                    )
                } else {
                    internal_pos_offset(field.offset_64() + span_field.offset_64()).to_string()
                };

                #[rustfmt::skip]
                write_it!(getters, "
                    get {span_field_name}() {{
                        const internal = this.#internal;
                        return {value_construct_fn_name}({pos}, internal.ast);
                    }}
                ");

                write_it!(to_json, "{span_field_name}: this.{span_field_name},\n");
            }
            continue;
        }

        if field_name == "type" {
            has_type_field = true;
        }

        let field_type = field.type_def(schema);
        let needs_cached_prop = local_cache_types.needs_cached_prop(field_type);
        // `Span`'s `start` and `end` can be loaded as `i32`s
        let value_fn = if is_span {
            i32_primitive_def.constructor_name(schema)
        } else {
            field_type.constructor_name(schema)
        };
        let internal_pos = internal_pos_offset(field.offset_64());

        // TODO: Currently we store all internal data in an object, stored as `#internal` property.
        // This is on assumption that private field access is relatively slow, so we only want to
        // incur a single private field fetch to get all the data.
        // But maybe creating these extra objects is more costly, and we'd be better off having
        // separate `#pos` and `#ast` private properties.
        // Benchmark it and find out which is faster.
        if needs_cached_prop {
            // Prefix property name with `$`, to avoid clashes with internal properties e.g. `pos`
            write_it!(extra_props, ", ${field_name}: void 0");

            #[rustfmt::skip]
            write_it!(getters, "
                get {field_name}() {{
                    const internal = this.#internal,
                        cached = internal.${field_name};
                    if (cached !== void 0) return cached;
                    return internal.${field_name} = {value_fn}({internal_pos}, internal.ast);
                }}
            ");
        } else {
            #[rustfmt::skip]
            write_it!(getters, "
                get {field_name}() {{
                    const internal = this.#internal;
                    return {value_fn}({internal_pos}, internal.ast);
                }}
            ");
        }

        write_it!(to_json, "{field_name}: this.{field_name},\n");
    }

    for (field_name, converter_name) in &struct_def.estree.add_fields {
        let converter = schema.meta_by_name(converter_name);
        if !converter.estree.raw_deser_lazy {
            continue;
        }

        let value = generate_added_field_value(converter, struct_def);

        #[rustfmt::skip]
        write_it!(getters, "
            get {field_name}() {{
                const internal = this.#internal;
                return {value};
            }}
        ");

        write_it!(to_json, "{field_name}: this.{field_name},\n");
    }

    let type_prop_init = if !has_type_field && !struct_def.estree.no_type {
        to_json = format!("type: '{struct_name}',\n{to_json}");
        format!("type = '{struct_name}';")
    } else {
        String::new()
    };

    let cache_key_offset = cache_key_offsets[struct_def.id()];
    let (pos_cache_key, cache_key_comment) = if cache_key_offset == 0 {
        (Cow::Borrowed("pos"), "")
    } else {
        (
            pos_offset(cache_key_offset),
            "\n// `pos` would be same as one of fields, so add offset to ensure unique cache key",
        )
    };

    // Generate class.
    // Note: `[inspectSymbol]() {}` method makes `console.log` show deserialized value.
    // TODO: Add `visit` method to all classes which are nodes?
    #[rustfmt::skip]
    write_it!(state.constructors, "
        export class {struct_name} {{
            {type_prop_init}
            #internal;

            constructor(pos, ast) {{
                if (ast?.token !== TOKEN) constructorError();

                const {{ nodes }} = ast; {cache_key_comment}
                const cached = nodes.get({pos_cache_key});
                if (cached !== void 0) return cached;

                this.#internal = {{ pos, ast {extra_props} }};
                nodes.set({pos_cache_key}, this);
            }}

            {getters}

            toJSON() {{
                return {{
                    {to_json}
                }};
            }}

            [inspectSymbol]() {{
                return Object.setPrototypeOf(this.toJSON(), Debug{struct_name}.prototype);
            }}
        }}

        const Debug{struct_name} = class {struct_name} {{}};
    ");

    // Generate walk function
    if !is_walked {
        return;
    }

    let walk_fn_name = struct_def.walk_name(schema);

    let is_node = has_type_field || !struct_def.estree.no_type;
    if !is_node {
        // Type which is intermediary only. Is not an AST node, and cannot be visited.
        // Just walk its fields.
        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                {walk_stmts}
            }}
        ");
        return;
    }

    // AST node which can be visited
    if walk_stmts.is_empty() {
        // Leaf node. Just a single visitor.
        let node_type_id = state.next_leaf_node_type_id;
        state.next_leaf_node_type_id += 1;

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                const visit = visitors[{node_type_id}];
                if (visit !== null) visit(new {struct_name}(pos, ast));
            }}
        ");

        write_it!(state.leaf_node_type_ids_map, "['{struct_name}', {node_type_id}],\n");
    } else {
        // AST node with children. 2 visitors for enter and exit.
        let node_type_id = state.next_non_leaf_node_type_id;
        state.next_non_leaf_node_type_id += 1;

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                const enterExit = visitors[{node_type_id}];
                let node, enter, exit = null;
                if (enterExit !== null) {{
                    ({{ enter, exit }} = enterExit);
                    node = new {struct_name}(pos, ast);
                    if (enter !== null) enter(node);
                }}

                {walk_stmts}

                if (exit !== null) exit(node);
            }}
        ");

        write_it!(state.non_leaf_node_type_ids_map, "['{struct_name}', {node_type_id}],\n");
    }

    write_it!(state.walked_constructor_names, "{struct_name}, ");
}

static UINT8_POS_OFFSET_REGEX: Lazy<Regex> = lazy_regex!(r"uint8\[POS_OFFSET\.([a-zA-Z_]+)\]");

/// Generate getter value for a field added by `#[estree(add_fields(...))]`.
fn generate_added_field_value(converter: &MetaType, struct_def: &StructDef) -> String {
    let raw_deser = converter.estree.raw_deser.as_deref().unwrap_or_else(|| {
        panic!("`raw_deser_lazy` converter `{}` must have `raw_deser`", converter.name())
    });

    let unsupported = UINT8_POS_OFFSET_REGEX.replace_all(raw_deser, "");
    assert!(
        !unsupported.contains('\n')
            && !["POS", "DESER", "THIS", "SOURCE_TEXT", "int", "float"]
                .iter()
                .any(|token| unsupported.contains(token)),
        "`raw_deser_lazy` converter `{}` can only read `uint8[POS_OFFSET.<field>]`",
        converter.name()
    );

    UINT8_POS_OFFSET_REGEX
        .replace_all(raw_deser, |captures: &Captures| {
            let field = struct_def.field_by_name(&captures[1]);
            let pos = internal_pos_offset(field.offset_64());
            format!("internal.ast.buffer[{pos}]")
        })
        .into_owned()
}

/// Generate construct and walk functions for an enum.
fn generate_enum(
    enum_def: &EnumDef,
    state: &mut State,
    is_walked: bool,
    walk_statuses: &IndexVec<TypeId, WalkStatus>,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    // Enums which are not in ESTree AST (not ESTree, or marked `#[estree(skip)]`) don't get
    // a construct function, but may need a walk function if they're contained in a walked field
    let is_constructed = enum_def.generates_derive(estree_derive_id) && !enum_def.estree.skip;
    if !is_constructed && !is_walked {
        return;
    }

    let type_name = enum_def.name();
    let payload_offset = enum_def.layout_64().align;

    let mut variants = enum_def
        .all_variants(schema)
        .filter(|variant| !should_skip_enum_variant(variant))
        .collect::<Vec<_>>();
    variants.sort_by_key(|variant| variant.discriminant);

    let mut construct_cases = String::new();
    let mut walk_cases = String::new();
    for variant in variants {
        write_it!(construct_cases, "case {}: ", variant.discriminant);
        write_it!(walk_cases, "case {}: ", variant.discriminant);

        if let Some(variant_type) = variant.field_type(schema) {
            let payload_pos = pos_offset(payload_offset);

            let variant_construct_fn_name = variant_type.constructor_name(schema);
            write_it!(construct_cases, "return {variant_construct_fn_name}({payload_pos}, ast);");

            // Only walk variants which need to be walked themselves
            if walk_statuses[variant_type.id()] == WalkStatus::Walk {
                let variant_walk_fn_name = variant_type.walk_name(schema);
                write_it!(
                    walk_cases,
                    "{variant_walk_fn_name}({payload_pos}, ast, visitors); return;"
                );
            } else {
                write_it!(walk_cases, "return;");
            }
        } else {
            if is_constructed {
                write_it!(
                    construct_cases,
                    "return '{}';",
                    get_fieldless_variant_value(enum_def, variant)
                );
            }
            write_it!(walk_cases, "return;");
        }
    }

    // Generate construct function
    if is_constructed {
        let construct_fn_name = enum_def.constructor_name(schema);

        #[rustfmt::skip]
        write_it!(state.constructors, "
            function {construct_fn_name}(pos, ast) {{
                switch(ast.buffer[pos]) {{
                    {construct_cases}
                    default: throw new Error(`Unexpected discriminant ${{ast.buffer[pos]}} for {type_name}`);
                }}
            }}
        ");
    }

    // Generate walk function
    if is_walked {
        let walk_fn_name = enum_def.walk_name(schema);

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                switch(ast.buffer[pos]) {{
                    {walk_cases}
                    default: throw new Error(`Unexpected discriminant ${{ast.buffer[pos]}} for {type_name}`);
                }}
            }}
        ");
    }
}

/// Generate construct function for a primitive.
/// Note: Primitives don't require walk functions.
fn generate_primitive(primitive_def: &PrimitiveDef, state: &mut State, schema: &Schema) {
    let js_str_body;
    // Generate code to deserialize value
    #[expect(clippy::match_same_arms)]
    let ret = match primitive_def.name() {
        // Reuse constructor for `&str`
        "Str" | "Ident" => return,
        // Dummy type
        "PointerAlign" | "NodeIdCounter" => return,
        "bool" => "return ast.buffer[pos] === 1;",
        "u8" => "return ast.buffer[pos];",
        // "u16" => "return uint16[pos >> 1];",
        "u32" => "return ast.buffer.int32[pos >> 2] >>> 0;",
        "i32" => "return ast.buffer.int32[pos >> 2];",
        // Will be approximate if larger than `Number.MAX_SAFE_INTEGER`
        #[rustfmt::skip]
        "u64" => "
            const { int32 } = ast.buffer,
                pos32 = pos >> 2;
            return (int32[pos32] >>> 0)
                + (int32[pos32 + 1] >>> 0) * /* 2^32 */ 4294967296;
        ",
        // Will be approximate if larger than `Number.MAX_SAFE_INTEGER`
        #[rustfmt::skip]
        "u128" => "
            const { int32 } = ast.buffer,
                pos32 = pos >> 2;
            return (int32[pos32] >>> 0)
                + (int32[pos32 + 1] >>> 0) * /* 2^32 */ 4294967296
                + (int32[pos32 + 2] >>> 0) * /* 2^64 */ 18446744073709551616
                + (int32[pos32 + 3] >>> 0) * /* 2^96 */ 79228162514264337593543950336;
        ",
        "f64" => "return ast.buffer.float64[pos >> 3];",
        "&str" => STR_DESERIALIZER_BODY,
        "JSStr" => {
            js_str_body = format!(
                "
                const {{ buffer }} = ast;
                if (buffer[pos + 12] === 0) return constructStr(pos, ast);
                const {{ int32 }} = buffer;
                {WTF8_DESERIALIZER_BODY}
            "
            );
            &js_str_body
        }
        // Reuse constructors for zeroed and atomic types
        type_name if type_name.starts_with("NonZero") => return,
        type_name if type_name.starts_with("Atomic") => return,
        type_name => panic!("Cannot generate constructor for primitive `{type_name}`"),
    };

    // Generate construct function
    let construct_fn_name = primitive_def.constructor_name(schema);

    #[rustfmt::skip]
    write_it!(state.constructors, "
        function {construct_fn_name}(pos, ast) {{
            {ret}
        }}
    ");
}

// TODO: Alter this in line with the more efficient version in eager deserializer
static STR_DESERIALIZER_BODY: &str = "
    const pos32 = pos >> 2,
        { buffer } = ast,
        { int32 } = buffer,
        len = int32[pos32 + 2];
    if (len === 0) return '';

    pos = int32[pos32];
    if (ast.sourceIsAscii) {
        const { sourceStartPos } = ast;
        if (pos >= sourceStartPos) return ast.sourceText.substr(pos - sourceStartPos, len);
    }

    // Longer strings use `TextDecoder`
    // TODO: Find best switch-over point
    const end = pos + len;
    if (len > 50) return decodeStr(buffer.subarray(pos, end));

    // Shorter strings decode by hand to avoid native call
    let out = '',
        c;
    do {
        c = buffer[pos++];
        if (c < 0x80) {
            out += fromCodePoint(c);
        } else {
            out += decodeStr(buffer.subarray(pos - 1, end));
            break;
        }
    } while (pos < end);

    return out;
";

/// Generate construct and walk functions for an `Option`.
fn generate_option(
    option_def: &OptionDef,
    state: &mut State,
    is_walked: bool,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = option_def.inner_type(schema);
    let is_constructed = !should_skip_innermost_type(inner_type, estree_derive_id, schema);
    if !is_constructed && !is_walked {
        return;
    }

    let inner_layout = inner_type.layout_64();

    let (none_condition, payload_pos) = if option_def.layout_64().size == inner_layout.size {
        let niche = inner_layout.niche.clone().unwrap();
        let none_condition = match niche.size {
            1 => format!("ast.buffer[{}] === {}", pos_offset(niche.offset), niche.value()),
            // 2 => format!("ast.buffer.uint16[{}] === {}", pos_offset_shift(niche.offset, 1), niche.value()),
            4 => format!(
                "ast.buffer.int32[{}] === {}",
                pos_offset_shift(niche.offset, 2),
                niche.value()
            ),
            8 if niche.is_pointer => {
                // `None` is a null pointer. Checking the bottom 32 bits of the pointer are 0
                // is sufficient, because a non-null pointer never has its bottom 32 bits all 0.
                // See comment in `get_option_none_condition_and_offset` in `raw_transfer.rs`.
                assert_eq!(niche.value(), 0);
                format!("ast.buffer.int32[{}] === 0", pos_offset_shift(niche.offset, 2))
            }
            8 => {
                let value = niche.value();
                format!(
                    "ast.buffer.int32[{}] === {} && ast.buffer.int32[{}] === {}",
                    pos_offset_shift(niche.offset, 2),
                    value & u128::from(u32::MAX),
                    pos_offset_shift(niche.offset + 4, 2),
                    value >> 32,
                )
            }
            size => panic!("Invalid niche size: {size}"),
        };
        (none_condition, Cow::Borrowed("pos"))
    } else {
        ("ast.buffer[pos] === 0".to_string(), pos_offset(inner_layout.align))
    };

    // Generate construct function
    if is_constructed {
        let construct_fn_name = option_def.constructor_name(schema);
        let inner_construct_fn_name = inner_type.constructor_name(schema);

        #[rustfmt::skip]
        write_it!(state.constructors, "
            function {construct_fn_name}(pos, ast) {{
                if ({none_condition}) return null;
                return {inner_construct_fn_name}({payload_pos}, ast);
            }}
        ");
    }

    // Generate walk function
    if is_walked {
        let walk_fn_name = option_def.walk_name(schema);
        let inner_walk_fn_name = inner_type.walk_name(schema);

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                if (!({none_condition})) {inner_walk_fn_name}({payload_pos}, ast, visitors);
            }}
        ");
    }
}

/// Generate construct and walk functions for a `Box`.
fn generate_box(
    row_def: &RowDef,
    state: &mut State,
    is_walked: bool,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = row_def.inner_type(schema);
    let is_constructed = !should_skip_innermost_type(inner_type, estree_derive_id, schema);
    if !is_constructed && !is_walked {
        return;
    }

    // Generate construct function
    if is_constructed {
        let construct_fn_name = row_def.constructor_name(schema);
        let inner_construct_fn_name = inner_type.constructor_name(schema);

        #[rustfmt::skip]
        write_it!(state.constructors, "
            function {construct_fn_name}(pos, ast) {{
                return {inner_construct_fn_name}(ast.rowPos(ast.buffer.int32[pos >> 2]), ast);
            }}
        ");
    }

    // Generate walk function
    if is_walked {
        let walk_fn_name = row_def.walk_name(schema);
        let inner_walk_fn_name = inner_type.walk_name(schema);

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                return {inner_walk_fn_name}(ast.rowPos(ast.buffer.int32[pos >> 2]), ast, visitors);
            }}
        ");
    }
}

/// Generate construct and walk functions for a `Vec`.
fn generate_vec(
    vec_def: &VecDef,
    state: &mut State,
    is_walked: bool,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = vec_def.inner_type(schema);
    let is_constructed = !should_skip_innermost_type(inner_type, estree_derive_id, schema);
    if !is_constructed && !is_walked {
        return;
    }

    let inner_type_size = inner_type.layout_64().size;

    let ptr_pos32 = pos32_offset(VEC_PTR_FIELD_OFFSET);
    let len_pos32 = pos32_offset(VEC_LEN_FIELD_OFFSET);

    // Generate construct function
    if is_constructed {
        let construct_fn_name = vec_def.constructor_name(schema);
        let (inner_construct_fn_name, inner_construct_fn) = match inner_type {
            TypeDef::Struct(inner_struct) => {
                let inner_struct_name = inner_struct.name();
                let inner_construct_fn_name = format!("construct{inner_struct_name}");
                #[rustfmt::skip]
                let inner_construct_fn = format!("
                    function {inner_construct_fn_name}(pos, ast) {{
                        return new {inner_struct_name}(pos, ast);
                    }}
                ");
                (inner_construct_fn_name, inner_construct_fn)
            }
            _ => (inner_type.constructor_name(schema), String::new()),
        };

        #[rustfmt::skip]
        write_it!(state.constructors, "
            function {construct_fn_name}(pos, ast) {{
                const {{ int32 }} = ast.buffer,
                    pos32 = pos >> 2;
                return new NodeArray(
                    int32[{ptr_pos32}],
                    int32[{len_pos32}],
                    {inner_type_size},
                    {inner_construct_fn_name},
                    ast,
                );
            }}

            {inner_construct_fn}
        ");
    }

    // Generate walk function
    if is_walked {
        let walk_fn_name = vec_def.walk_name(schema);
        let inner_walk_fn_name = inner_type.walk_name(schema);

        #[rustfmt::skip]
        write_it!(state.walkers, "
            function {walk_fn_name}(pos, ast, visitors) {{
                const {{ int32 }} = ast.buffer,
                    pos32 = pos >> 2;
                pos = int32[{ptr_pos32}];
                const endPos = pos + int32[{len_pos32}] * {inner_type_size};
                while (pos < endPos) {{
                    {inner_walk_fn_name}(pos, ast, visitors);
                    pos += {inner_type_size};
                }}
            }}
        ");
    }
}

/// Get if a struct field should be walked.
///
/// A field which is skipped (`#[estree(skip)]`, `#[estree(prepend_to)]`, or `#[estree(append_to)]`)
/// is not serialized as its own property, but its value is often serialized some other way,
/// e.g. `Class::heritage` via `add_fields` on `Class`,
/// `VariableDeclarator::type_annotation` via `#[estree(via = VariableDeclaratorId)]` on `id`,
/// or `ArrayPattern::rest` appended to `elements`.
/// So walk skipped fields too, if the innermost type has a visitor in Rust's `Visit` trait.
/// That excludes fields which aren't part of the AST tree e.g. `Program::comments`.
///
/// Whether the field is actually walked also depends on whether its type contains any walked nodes.
fn is_walked_field(field: &FieldDef, schema: &Schema) -> bool {
    if !should_skip_field(field, schema) {
        return true;
    }

    match field.type_def(schema).innermost_type(schema) {
        TypeDef::Struct(struct_def) => struct_def.visit.has_visitor(),
        TypeDef::Enum(enum_def) => enum_def.visit.has_visitor(),
        _ => false,
    }
}

/// Generate internal pos offset string.
///
/// * If `offset == 0` -> `internal.pos`.
/// * Otherwise -> `internal.pos + <offset>` (e.g. `internal.pos + 8`).
fn internal_pos_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    if offset == 0 { Cow::Borrowed("internal.pos") } else { format_cow!("internal.pos + {offset}") }
}

/// Trait to get function names for constructor and walk functions for a type.
///
/// * Constructor:
///   * Structs: `new <type name>`
///   * All other types: `construct<type name>`
/// * Walk: `walk<type name>`
pub(super) trait FunctionNames {
    fn constructor_name(&self, schema: &Schema) -> String {
        format!("construct{}", self.plain_name(schema))
    }

    fn walk_name(&self, schema: &Schema) -> String {
        format!("walk{}", self.plain_name(schema))
    }

    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str>;
}

impl FunctionNames for TypeDef {
    fn constructor_name(&self, schema: &Schema) -> String {
        match self {
            TypeDef::Struct(def) => def.constructor_name(schema),
            TypeDef::Enum(def) => def.constructor_name(schema),
            TypeDef::Primitive(def) => def.constructor_name(schema),
            TypeDef::Option(def) => def.constructor_name(schema),
            TypeDef::Row(def) => def.constructor_name(schema),
            TypeDef::Vec(def) => def.constructor_name(schema),
            TypeDef::Cell(def) => def.constructor_name(schema),
            TypeDef::Pointer(def) => def.constructor_name(schema),
        }
    }

    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        match self {
            TypeDef::Struct(def) => def.plain_name(schema),
            TypeDef::Enum(def) => def.plain_name(schema),
            TypeDef::Primitive(def) => def.plain_name(schema),
            TypeDef::Option(def) => def.plain_name(schema),
            TypeDef::Row(def) => def.plain_name(schema),
            TypeDef::Vec(def) => def.plain_name(schema),
            TypeDef::Cell(def) => def.plain_name(schema),
            TypeDef::Pointer(def) => def.plain_name(schema),
        }
    }
}

impl FunctionNames for StructDef {
    fn constructor_name(&self, _schema: &Schema) -> String {
        format!("new {}", self.name())
    }

    fn plain_name(&self, _schema: &Schema) -> Cow<'_, str> {
        Cow::Borrowed(self.name())
    }
}

impl FunctionNames for EnumDef {
    fn plain_name(&self, _schema: &Schema) -> Cow<'_, str> {
        Cow::Borrowed(self.name())
    }
}

macro_rules! impl_deser_name_concat {
    ($ty:ident, $prefix:expr) => {
        impl FunctionNames for $ty {
            fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
                format_cow!("{}{}", $prefix, self.inner_type(schema).plain_name(schema))
            }
        }
    };
}

impl_deser_name_concat!(OptionDef, "Option");
impl_deser_name_concat!(RowDef, "Box");
impl_deser_name_concat!(VecDef, "Vec");

impl FunctionNames for PrimitiveDef {
    fn plain_name<'s>(&'s self, _schema: &'s Schema) -> Cow<'s, str> {
        let type_name = self.name();
        if matches!(type_name, "&str" | "Str" | "Ident") {
            // Use 1 constructor for `&str`, `Str`, and `Ident`
            Cow::Borrowed("Str")
        } else if let Some(type_name) = type_name.strip_prefix("NonZero") {
            // Use zeroed type's constructor for `NonZero*` types
            Cow::Borrowed(type_name)
        } else if let Some(type_name) = type_name.strip_prefix("Atomic") {
            // Use standard type's constructor for `Atomic*` types
            Cow::Borrowed(type_name)
        } else {
            upper_case_first(type_name)
        }
    }
}

// `Cell`s use same construct and walk functions as inner type, as layout is identical
impl FunctionNames for CellDef {
    fn constructor_name<'s>(&'s self, schema: &'s Schema) -> String {
        self.inner_type(schema).constructor_name(schema)
    }

    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        self.inner_type(schema).plain_name(schema)
    }
}

// Plain pointers have no row offset. Give them distinct helpers.
impl FunctionNames for PointerDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        format_cow!("Pointer{}", self.inner_type(schema).plain_name(schema))
    }
}
