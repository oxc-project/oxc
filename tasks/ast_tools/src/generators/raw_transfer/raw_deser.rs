//! Placeholders in custom deserializers (`#[estree(raw_deser = "...")]`), and the replacers
//! which substitute code for them.
//!
//! [`replace_placeholders`] replaces them all. In the order they're replaced:
//! `DISCRIMINANT`, `THIS`, `POS_OFFSET` / `OFFSET`, `POS`, `DESER`, `SOURCE_TEXT`, `PARENT_NODE`.

use std::borrow::Cow;

use cow_utils::CowUtils;
use lazy_regex::{Captures, Lazy, Regex, lazy_regex, regex::Replacer};
use rustc_hash::FxHashSet;

use crate::{
    schema::{Def, Schema, StructDef, TypeDef, extensions::layout::GetOffset},
    utils::write_it,
};

use super::{
    context::Context,
    deser_expr::{generate_deser_expr, is_inlined_type},
    deser_name::DeserializeFunctionName,
    pos::{PosExpr, pos_offset},
    vecs::VEC_LEN_FIELD_OFFSET,
};

/// Replace placeholders in a converter's `raw_deser` code.
///
/// - `struct_def`: Struct which the converter is for. `None` if converter is for an enum.
/// - `offset`: Offset of `POS` from `pos`.
/// - `parent`: JS variable which holds the parent of the value the converter produces.
/// - `dependent_field_names`: Set which names of fields referenced with `THIS.field` are added to.
///   If `None`, `THIS` is not replaced.
///
/// `SOURCE_TEXT` and `PARENT_NODE` have no replacers:
///
/// - `SOURCE_TEXT` is replaced with `STATE.sourceText`.
/// - `PARENT_NODE` is replaced with `parent`. Custom deserializers must not refer to
///   the parent in any other way.
///
/// Returns value (the last line of the code), and preamble (all lines before it, which must run
/// before calculating value). Preamble is `None` if code is only 1 line, and no `DESER`
/// expression requires a preamble.
pub(super) fn replace_placeholders(
    raw_deser: &str,
    struct_def: Option<&StructDef>,
    offset: u32,
    parent: &str,
    dependent_field_names: Option<&mut FxHashSet<String>>,
    ctx: &Context,
) -> (String, Option<String>) {
    let value = DISCRIMINANT_REGEX.replace_all(raw_deser, DiscriminantReplacer::new(ctx.schema));

    let value = match dependent_field_names {
        Some(dependent_field_names) => {
            THIS_REGEX.replace_all(&value, ThisReplacer::new(dependent_field_names))
        }
        None => Cow::Borrowed(value.as_ref()),
    };

    // Resolve `POS_OFFSET` / `POS` before `DESER`, so `DeserReplacer` sees normalized position args
    let value = POS_OFFSET_REGEX
        .replace_all(&value, PosOffsetReplacer::new(ctx.schema, struct_def, offset));
    let value = POS_REGEX.replace_all(&value, PosReplacer::new(offset));
    let mut deser_replacer = DeserReplacer::new(ctx);
    let value = deser_replacer.replace(&value);
    let value = value.cow_replace("SOURCE_TEXT", "STATE.sourceText");
    let value = value.cow_replace("PARENT_NODE", parent);

    let value = value.trim();
    let (value, preamble) = match value.rsplit_once('\n') {
        Some((preamble, value)) => (value, Some(preamble.to_string())),
        None => (value, None),
    };
    let preamble = deser_replacer.prepend_preamble(preamble);

    (value.trim().to_string(), preamble)
}

/// Matches `DISCRIMINANT<Enum>(Variant)`, the discriminant of `Enum::Variant`.
pub static DISCRIMINANT_REGEX: Lazy<Regex> =
    lazy_regex!(r"DISCRIMINANT<([A-Za-z0-9_]+)>\(([A-Za-z0-9_]+)\)");

/// Replacer for `DISCRIMINANT<Enum>(Variant)` in `raw_deser`.
/// Replaces it with the discriminant of `Enum::Variant`.
///
/// e.g. `DISCRIMINANT<ArrowFunctionBody>(FunctionBody)` is replaced with `64`.
/// `Variant` can be one of the enum's own variants, or an inherited variant.
///
/// Must run before all other replacements, so they can't alter enum or variant names
/// (e.g. a name containing `POS`).
///
/// # Panics
/// Panics if `Enum` is not an enum, or has no variant called `Variant`.
pub struct DiscriminantReplacer<'s> {
    schema: &'s Schema,
}

impl<'s> DiscriminantReplacer<'s> {
    /// Create [`DiscriminantReplacer`].
    pub fn new(schema: &'s Schema) -> Self {
        Self { schema }
    }
}

impl Replacer for DiscriminantReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 3);
        let enum_name = caps.get(1).unwrap().as_str();
        let variant_name = caps.get(2).unwrap().as_str();
        if let TypeDef::Enum(enum_def) = self.schema.type_by_name(enum_name)
            && let Some(variant) =
                enum_def.all_variants(self.schema).find(|variant| variant.name() == variant_name)
        {
            dst.push_str(&variant.discriminant.to_string());
        } else {
            panic!(
                "`DISCRIMINANT<{enum_name}>({variant_name})` in `raw_deser`: `{enum_name}` has no variant `{variant_name}`"
            );
        }
    }
}

/// Matches `THIS.field`, the value of another field of the object being deserialized.
/// `field` is the field's name in the ESTree AST (e.g. `THIS.start`).
static THIS_REGEX: Lazy<Regex> = lazy_regex!(r"THIS\.([a-zA-Z_]+)");

struct ThisReplacer<'d> {
    dependent_field_names: &'d mut FxHashSet<String>,
}

impl<'d> ThisReplacer<'d> {
    /// Create [`ThisReplacer`].
    fn new(dependent_field_names: &'d mut FxHashSet<String>) -> Self {
        Self { dependent_field_names }
    }
}

impl Replacer for ThisReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 2);
        let field_name = caps.get(1).unwrap().as_str();
        dst.push_str(field_name);
        self.dependent_field_names.insert(field_name.to_string());
    }
}

/// Matches `POS_OFFSET<Type>.field` and `OFFSET<Type>.field`.
/// `field` can be a path of nested fields (e.g. `span.start`).
/// The last part of the path can be `len`, if the field before it is a `Vec`
/// (e.g. `decorators.len` is the position of the length of `decorators`).
///
/// * `POS_OFFSET<Type>.field` is the position of the field in a `Type` which is at `POS`.
/// * `OFFSET<Type>.field` is the offset of the field within `Type`.
///
/// In converters for structs, `<Type>` can be omitted, and defaults to that struct.
static POS_OFFSET_REGEX: Lazy<Regex> =
    lazy_regex!(r"\b(POS_)?OFFSET(?:<([A-Za-z]+)>)?\.([a-zA-Z_]+(?:\.[a-zA-Z_]+)*)");

struct PosOffsetReplacer<'s, 'd> {
    schema: &'s Schema,
    /// Struct which converter is for. `None` if converter is for an enum.
    struct_def: Option<&'d StructDef>,
    /// Offset of `POS` from `pos`
    offset: u32,
}

impl<'s, 'd> PosOffsetReplacer<'s, 'd> {
    /// Create [`PosOffsetReplacer`].
    fn new(schema: &'s Schema, struct_def: Option<&'d StructDef>, offset: u32) -> Self {
        Self { schema, struct_def, offset }
    }
}

impl Replacer for PosOffsetReplacer<'_, '_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 4);

        let struct_def = if let Some(struct_name) = caps.get(2) {
            self.schema.type_by_name(struct_name.as_str()).as_struct().unwrap()
        } else {
            self.struct_def
                .expect("`POS_OFFSET` / `OFFSET` in converter for an enum must specify the type")
        };

        let mut field_names = caps.get(3).unwrap().as_str().split('.');
        let field_name = field_names.next().unwrap();
        let field = struct_def.field_by_name(field_name);
        let mut offset = field.offset_64();
        let mut type_def = field.type_def(self.schema);
        for field_name in field_names {
            if let TypeDef::Vec(vec_def) = type_def {
                assert!(
                    field_name == "len",
                    "`{}` has no field `{field_name}`. Only `len` is supported.",
                    vec_def.name()
                );
                offset += VEC_LEN_FIELD_OFFSET;
                continue;
            }

            let struct_def = type_def.as_struct().unwrap();
            let field = struct_def.field_by_name(field_name);
            offset += field.offset_64();
            type_def = field.type_def(self.schema);
        }

        if caps.get(1).is_some() {
            dst.push_str(&pos_offset(self.offset + offset));
        } else {
            write_it!(dst, "{offset}");
        }
    }
}

/// Matches `POS`, the position of the struct or enum which the converter is for.
/// In a converter for an enum variant, it's the position of the variant's payload
/// (or of the boxed value, if all the enum's variants are boxed).
///
/// Also matches `POS` within a longer name, so `POS_OFFSET` must be replaced before `POS`.
#[expect(clippy::trivial_regex)]
static POS_REGEX: Lazy<Regex> = lazy_regex!("POS");

struct PosReplacer {
    offset: u32,
}

impl PosReplacer {
    fn new(offset: u32) -> Self {
        Self { offset }
    }
}

impl Replacer for PosReplacer {
    fn replace_append(&mut self, _caps: &Captures, dst: &mut String) {
        dst.push_str(&pos_offset(self.offset));
    }
}

/// Matches a position argument of a `DESER` call, after `POS` / `POS_OFFSET` have been replaced:
/// `pos`, `pos + N`, or `((pos + N) | 0)` (as generated by [`pos_offset`]).
static DESER_POS_ARG_REGEX: Lazy<Regex> =
    lazy_regex!(r"^(?:pos(?:\s*\+\s*(\d+))?|\(\(pos\s*\+\s*(\d+)\)\s*\|\s*0\))$");

/// Replacer for `DESER[Type](...)` in `raw_deser`.
///
/// Arguments are:
///
/// 1. Position of the `Type`.
/// 2. Parent of the value. Required if `Type`'s deserializer function takes a `parent` param
///    (see `get_parent_types`), and not allowed otherwise.
/// 3. Array to push elements onto. Optional, and only allowed if `Type` is a `Vec` which is
///    a concat target.
///
/// Apart from the parent argument:
///
/// - `DESER[Type](POS)` / `DESER[Type](POS_OFFSET.field)` (a single position argument)
///   is replaced with an expression which deserializes a `Type` at that position.
///   The deserializer is inlined, if the type is one which is inlined.
/// - `DESER[Type](...)` with any other arguments is replaced with a call to `Type`'s
///   deserializer function with those arguments.
///   This is not possible for types whose deserializers are inlined.
///
/// `DESER[Type]` must always be called. It cannot be used to refer to the deserializer function.
struct DeserReplacer<'s> {
    ctx: &'s Context<'s>,
    /// Preamble required by `DESER` expressions (strings require one).
    /// Only declarations, so it can go at start of the converter's code.
    preamble: Option<String>,
}

impl<'s> DeserReplacer<'s> {
    fn new(ctx: &'s Context<'s>) -> Self {
        Self { ctx, preamble: None }
    }

    /// Replace all `DESER[Type](...)` in `code`.
    fn replace(&mut self, code: &str) -> String {
        let mut out = String::with_capacity(code.len());
        let mut rest = code;
        while let Some(index) = rest.find("DESER[") {
            out.push_str(&rest[..index]);
            rest = &rest[index + "DESER[".len()..];

            let type_name_len = rest.find("](").expect("`DESER[Type]` must be followed by `(`");
            let type_name = &rest[..type_name_len];
            let (args, after_call) = Self::split_call_args(&rest[type_name_len + "](".len()..]);
            rest = after_call;
            self.replace_call(type_name, &args, &mut out);
        }

        out.push_str(rest);
        out
    }

    /// Split arguments of a call at top-level commas.
    ///
    /// `code` is the code after the opening `(` of the call.
    /// Returns the arguments (trimmed), and the code after the closing `)` of the call.
    ///
    /// Brackets within arguments must be balanced. Brackets and commas within string literals
    /// are not supported.
    fn split_call_args(code: &str) -> (Vec<&str>, &str) {
        let mut args = vec![];
        let mut depth = 0u32;
        let mut arg_start = 0;
        for (index, byte) in code.bytes().enumerate() {
            match byte {
                b'(' | b'[' | b'{' => depth += 1,
                b')' if depth == 0 => {
                    let arg = code[arg_start..index].trim();
                    // `()` is a call with no arguments, not a call with 1 empty argument
                    if !arg.is_empty() || !args.is_empty() {
                        args.push(arg);
                    }
                    return (args, &code[index + 1..]);
                }
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => {
                    args.push(code[arg_start..index].trim());
                    arg_start = index + 1;
                }
                _ => {}
            }
        }

        panic!("Unterminated call in custom deserializer: `{code}`");
    }

    /// Replace `DESER[Type](...)`, a call with arguments `args`.
    ///
    /// The replacement is added to `out`.
    fn replace_call(&mut self, type_name: &str, args: &[&str], out: &mut String) {
        let type_def = self.ctx.schema.type_by_name(type_name);

        // Check the call has the right number of arguments
        let takes_parent = self.ctx.parent_types[type_def.id()];
        let takes_arr = matches!(
            type_def,
            TypeDef::Vec(vec_def) if self.ctx.concat_target_vec_ids.contains(&vec_def.id)
        );
        let min_arg_count = 1 + usize::from(takes_parent);
        let max_arg_count = min_arg_count + usize::from(takes_arr);
        assert!(
            (min_arg_count..=max_arg_count).contains(&args.len()),
            "`DESER[{type_name}]` called with {} argument(s), but expects `pos`{}{}",
            args.len(),
            if takes_parent { ", `parent`" } else { "" },
            if takes_arr { " (and optionally `arr`)" } else { "" },
        );

        let mut args = args.iter().copied();
        let pos = args.next().unwrap();
        // If deserializer function doesn't take a `parent` param, `parent` is not used
        let parent = if takes_parent { args.next().unwrap() } else { "" };
        let arr = args.next();

        if arr.is_none()
            && let Some(caps) = DESER_POS_ARG_REGEX.captures(pos)
        {
            // Offset is in capture 1 for `pos + N`, or capture 2 for `((pos + N) | 0)`
            let offset = caps
                .get(1)
                .or_else(|| caps.get(2))
                .map_or(0, |m| m.as_str().parse::<u32>().unwrap());
            // `DESER` expression may be anywhere in converter's code, and its preamble goes at
            // start of converter's code, so preamble must be only declarations
            let (deser, preamble, _) =
                generate_deser_expr(type_def, PosExpr::Offset(offset), parent, true, self.ctx);
            if let Some(preamble) = preamble {
                // Preambles are only declarations, so repeating a declaration is harmless
                self.preamble = Some(match self.preamble.take() {
                    Some(existing) => format!("{existing}\n{preamble}"),
                    None => preamble,
                });
            }
            out.push_str(&deser);
        } else {
            assert!(
                !is_inlined_type(type_def, self.ctx),
                "Inlined deserializer `DESER[{type_name}]` must be called with a single `POS` or `POS_OFFSET` argument",
            );
            // Arguments may contain `DESER` themselves
            let pos = self.replace(pos);
            let arr = arr.map(|arr| self.replace(arr));
            out.push_str(&type_def.deser_call(&pos, parent, arr.as_deref(), self.ctx));
        }
    }

    /// Add preamble required by `DESER` expressions to start of a converter's `preamble`.
    fn prepend_preamble(self, preamble: Option<String>) -> Option<String> {
        match (self.preamble, preamble) {
            (Some(deser_preamble), Some(preamble)) => Some(format!("{deser_preamble}\n{preamble}")),
            (deser_preamble, preamble) => deser_preamble.or(preamble),
        }
    }
}
