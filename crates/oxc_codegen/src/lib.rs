//! Oxc Codegen
//!
//! Code adapted from
//! * [esbuild](https://github.com/evanw/esbuild/blob/v0.24.0/internal/js_printer/js_printer.go)

#[cfg(not(feature = "sourcemap"))]
use std::marker::PhantomData;
use std::{borrow::Cow, cmp, slice};

use oxc_ast::ast::*;
use oxc_data_structures::{code_buffer::CodeBuffer, stack::Stack};
use oxc_ecmascript::with_number_literal;
use oxc_index::IndexVec;
use oxc_semantic::Scoping;
use oxc_span::{SourceType, Span};
use oxc_str::CompactStr;
use oxc_syntax::{
    class::ClassId,
    identifier::is_identifier_part_ascii,
    node::{GetNodeId, NodeId},
    operator::{BinaryOperator, UnaryOperator, UpdateOperator},
    precedence::{GetPrecedence, Precedence},
};
use rustc_hash::FxHashMap;

mod binary_expr_visitor;
mod cjs_module_lexer;
mod comment;
mod context;
mod r#gen;
mod operator;
mod options;
#[cfg(feature = "sourcemap")]
mod sourcemap_builder;
mod str;

use binary_expr_visitor::BinaryExpressionVisitor;
use comment::{CommentsMap, Slot};
use operator::Operator;
#[cfg(feature = "sourcemap")]
use sourcemap_builder::SourcemapBuilder;
use str::{Quote, cold_branch, invisible_escape, is_script_close_tag};

pub use context::Context;
use r#gen::GenStatement;
pub use r#gen::{Gen, GenExpr};
pub use options::{CodegenOptions, CommentOptions, LegalComment};

// Re-export `IndentChar` from `oxc_data_structures`
pub use oxc_data_structures::code_buffer::IndentChar;

#[repr(C, align(128))]
struct Align128<T>(pub(crate) T);

/// Lookup table for whether a byte which is last byte of output when printing an identifier
/// is one that needs a space printed after it.
///
/// Used by [`print_space_before_identifier`].
///
/// Non-ASCII characters can appear in various places (e.g. in strings),
/// but in such cases an ASCII character (e.g. `"`) is always printed after them.
/// Only case in which last byte of output can be non-ASCII when printing an identifier
/// or keyword (when [`print_space_before_identifier`] is called) is when what was
/// last printed was an identifier ending with a non-ASCII character.
/// So non-ASCII must be an identifier, and a space is required.
///
/// Non-ASCII characters in identifiers are extremely rare in real-world code,
/// so only the first 128 bytes of this table will ever be read.
/// Aligned on 128, so occupies 2 x 128-byte cache lines on Apple Silicon,
/// and 2 pairs of 64-byte cache lines on x86.
///
/// [`print_space_before_identifier`]: Codegen::print_space_before_identifier
static IDENT_BYTES: Align128<[bool; 256]> = {
    let mut slots = [true; 256];

    let mut i = 0u8;
    while i < 128 {
        slots[i as usize] = is_identifier_part_ascii(i as char);
        i += 1;
    }

    Align128(slots)
};

/// Output from [`Codegen::build`]
#[non_exhaustive]
pub struct CodegenReturn<'a> {
    /// The generated source code.
    pub code: String,

    /// The source map from the input source code to the generated source code.
    ///
    /// You must set [`CodegenOptions::source_map_path`] for this to be [`Some`].
    #[cfg(feature = "sourcemap")]
    pub map: Option<oxc_sourcemap::SourceMap<'a>>,

    #[cfg(not(feature = "sourcemap"))]
    _source_map_lifetime: PhantomData<&'a ()>,

    /// All the legal comments returned from [LegalComment::Linked] or [LegalComment::External].
    pub legal_comments: Vec<Comment>,
}

/// A code generator for printing JavaScript and TypeScript code.
///
/// ## Example
/// ```rust
/// use oxc_codegen::{Codegen, CodegenOptions};
/// use oxc_ast::ast::Program;
/// use oxc_parser::Source;
/// use oxc_allocator::Allocator;
/// use oxc_span::SourceType;
///
/// let allocator = Allocator::default();
/// let source = "const a = 1 + 2;";
/// let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
/// assert!(parsed.diagnostics.is_empty());
///
/// let js = Codegen::new().build(&parsed.program);
/// assert_eq!(js.code, "const a = 1 + 2;\n");
/// ```
pub struct Codegen<'a> {
    pub(crate) options: CodegenOptions,

    /// Original source code of the AST
    source_text: Option<&'a str>,

    scoping: Option<Scoping>,

    /// Private member name mappings for mangling
    private_member_mappings: Option<IndexVec<ClassId, FxHashMap<String, CompactStr>>>,

    /// Output Code
    code: CodeBuffer,

    // states
    prev_op_end: usize,
    /// A semicolon after an inline comment keeps it attached to the statement before `}`.
    inline_comment_end: usize,
    /// Output position after a regex or escaped identifier that requires a separating space
    /// before a following identifier, even if its last byte is not an identifier character.
    need_space_before_identifier: usize,
    need_space_before_dot: usize,
    print_next_indent_as_space: bool,
    binary_expr_stack: Stack<BinaryExpressionVisitor<'a>>,
    class_stack: Stack<ClassId>,
    next_class_id: ClassId,
    /// Syntax to emit for the current program or code fragment.
    source_type: SourceType,

    /// For avoiding `;` if the previous statement ends with `}`.
    needs_semicolon: bool,

    prev_op: Option<Operator>,

    start_of_stmt: usize,
    start_of_arrow_expr: usize,
    start_of_default_export: usize,
    restricted_argument: RestrictedArgument,

    /// Track the current indentation level
    indent: u32,

    /// Fast path for [CodegenOptions::single_quote]
    quote: Quote,

    // Builders
    comments: CommentsMap,
    comment_slots: Vec<u8>,
    available_slots: u8,
    has_property_key_annotations: bool,

    #[cfg(feature = "sourcemap")]
    sourcemap_builder: Option<SourcemapBuilder<'a>>,
}

/// A line break before the first token after `return`, `throw` or `yield` requires parentheses.
#[derive(Clone, Copy)]
enum RestrictedArgument {
    /// The comment printer opened a parenthesis that the argument printer must close.
    Wrapped,
    /// Output position before printing the argument.
    Unwrapped(usize),
    Inactive,
}

impl RestrictedArgument {
    fn is_wrapped(self) -> bool {
        matches!(self, Self::Wrapped)
    }

    fn is_unwrapped(self) -> bool {
        matches!(self, Self::Unwrapped(_))
    }

    fn at_start(self, position: usize) -> bool {
        matches!(self, Self::Unwrapped(start) if start == position)
    }
}

/// How [`Codegen::print_non_ascii_escaped`] escapes a non-ASCII character, by the grammar
/// of the text being printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NonAsciiEscape {
    /// An IdentifierName.
    Identifier,
    /// A regular expression's pattern source (raw text; an escaping backslash is consumed;
    /// astral characters become a surrogate pair, valid with or without the `u`/`v` flags).
    RegExp,
    /// An untagged template literal quasi (raw text; an escaping backslash is consumed, an
    /// LS/PS line continuation is respelled with LF, `</script` is escaped).
    TemplateRaw,
    /// A directive's raw string text (as `TemplateRaw`, without the `</script` handling).
    Directive,
}

impl Default for Codegen<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> From<Codegen<'a>> for String {
    fn from(val: Codegen<'a>) -> Self {
        val.into_source_text()
    }
}

impl<'a> From<Codegen<'a>> for Cow<'a, str> {
    fn from(val: Codegen<'a>) -> Self {
        Cow::Owned(val.into_source_text())
    }
}

// Public APIs
impl<'a> Codegen<'a> {
    /// Create a new code generator.
    ///
    /// This is equivalent to [`Codegen::default`].
    #[must_use]
    pub fn new() -> Self {
        let options = CodegenOptions::default();
        Self {
            options,
            source_text: None,
            scoping: None,
            private_member_mappings: None,
            code: CodeBuffer::default(),
            needs_semicolon: false,
            need_space_before_dot: 0,
            print_next_indent_as_space: false,
            binary_expr_stack: Stack::with_capacity(12),
            class_stack: Stack::with_capacity(4),
            next_class_id: ClassId::from_usize(0),
            prev_op_end: 0,
            inline_comment_end: 0,
            need_space_before_identifier: 0,
            prev_op: None,
            start_of_stmt: 0,
            start_of_arrow_expr: 0,
            start_of_default_export: 0,
            restricted_argument: RestrictedArgument::Inactive,
            source_type: SourceType::mjs(),
            indent: 0,
            quote: Quote::Double,
            comments: CommentsMap::default(),
            comment_slots: Vec::new(),
            available_slots: 0,
            has_property_key_annotations: false,
            #[cfg(feature = "sourcemap")]
            sourcemap_builder: None,
        }
    }

    /// Pass options to the code generator.
    #[must_use]
    pub fn with_options(mut self, options: CodegenOptions) -> Self {
        self.quote = if options.single_quote { Quote::Single } else { Quote::Double };
        self.code = CodeBuffer::with_indent(options.indent_char, options.indent_width);
        self.options = options;
        self
    }

    /// Sets the source text for the code generator.
    #[must_use]
    pub fn with_source_text(mut self, source_text: &'a str) -> Self {
        self.source_text = Some(source_text);
        self
    }

    /// Sets the source type for code fragments printed without a [`Program`].
    #[must_use]
    pub fn with_source_type(mut self, source_type: SourceType) -> Self {
        self.source_type = source_type;
        self
    }

    /// Set the scoping used to rename identifiers and labels.
    ///
    /// The symbol, reference, and label IDs in the AST must come from the semantic analysis that
    /// built `scoping`.
    #[must_use]
    pub fn with_scoping(mut self, scoping: Option<Scoping>) -> Self {
        self.scoping = scoping;
        self
    }

    /// Set private member name mappings for mangling.
    ///
    /// This allows renaming of private class members like `#field` -> `#a`.
    /// The Vec contains per-class mappings, indexed by class declaration order.
    #[must_use]
    pub fn with_private_member_mappings(
        mut self,
        mappings: Option<IndexVec<ClassId, FxHashMap<String, CompactStr>>>,
    ) -> Self {
        self.private_member_mappings = mappings;
        self
    }

    /// Print a [`Program`] into a string of source code.
    ///
    /// A source map will be generated if [`CodegenOptions::source_map_path`] is set.
    #[must_use]
    pub fn build(mut self, program: &Program<'a>) -> CodegenReturn<'a> {
        self.quote = if self.options.single_quote { Quote::Single } else { Quote::Double };
        self.source_text = Some(program.source_text);
        self.indent = self.options.initial_indent;
        self.build_comments(program);
        let comment_spacing = self.comments.len() * 2;
        self.code.reserve(program.source_text.len() + comment_spacing);
        #[cfg(feature = "sourcemap")]
        if let Some(path) = &self.options.source_map_path {
            self.sourcemap_builder = Some(SourcemapBuilder::new(path, program.source_text));
        }
        program.print(&mut self, Context::default());
        let legal_comments = self.handle_eof_linked_or_external_comments(program);
        let code = self.code.into_string();
        #[cfg(feature = "sourcemap")]
        let map = self.sourcemap_builder.map(|mut builder| {
            builder.finalize(code.as_bytes());
            builder.into_sourcemap()
        });
        CodegenReturn {
            code,
            #[cfg(feature = "sourcemap")]
            map,
            #[cfg(not(feature = "sourcemap"))]
            _source_map_lifetime: PhantomData,
            legal_comments,
        }
    }

    /// Turn what's been built so far into a string. Like [`build`],
    /// this fininishes a print and returns the generated source code. Unlike
    /// [`build`], no source map is generated.
    ///
    /// This is more useful for cases that progressively build code using [`print_expression`].
    ///
    /// [`build`]: Codegen::build
    /// [`print_expression`]: Codegen::print_expression
    #[must_use]
    pub fn into_source_text(self) -> String {
        self.code.into_string()
    }

    /// Push a single ASCII byte into the buffer.
    ///
    /// # Panics
    /// Panics if `byte` is not an ASCII byte (`0 - 0x7F`).
    #[inline]
    pub fn print_ascii_byte(&mut self, byte: u8) {
        self.code.print_ascii_byte(byte);
    }

    /// Push str into the buffer
    #[inline]
    pub fn print_str(&mut self, s: &str) {
        self.code.print_str_short(s);
    }

    /// Print an identifier name (binding, reference, label, private name, property key),
    /// `\u`-escaping non-ASCII characters when [CodegenOptions::ascii_only] is set.
    #[inline]
    pub fn print_name(&mut self, s: &str) {
        if self.options.ascii_only {
            self.print_ascii_name(s);
        } else {
            self.code.print_str_short(s);
        }
    }

    fn print_ascii_name(&mut self, s: &str) {
        // Match the overlapping loads in print_str_short so short identifiers
        // can reuse the same bytes for the ASCII check and the copy.
        #[inline]
        fn is_ascii(bytes: &[u8]) -> bool {
            let len = bytes.len();
            match len {
                0 | 1 => true, // A single byte of valid UTF-8 is ASCII.
                2..=3 => {
                    let head = u16::from_ne_bytes(bytes[..2].try_into().unwrap());
                    let tail = u16::from_ne_bytes(bytes[len - 2..].try_into().unwrap());
                    (head | tail) & 0x8080 == 0
                }
                4..=7 => {
                    let head = u32::from_ne_bytes(bytes[..4].try_into().unwrap());
                    let tail = u32::from_ne_bytes(bytes[len - 4..].try_into().unwrap());
                    (head | tail) & 0x8080_8080 == 0
                }
                8..=16 => {
                    let head = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
                    let tail = u64::from_ne_bytes(bytes[len - 8..].try_into().unwrap());
                    (head | tail) & 0x8080_8080_8080_8080 == 0
                }
                _ => bytes.is_ascii(),
            }
        }
        if is_ascii(s.as_bytes()) {
            self.code.print_str_short(s);
        } else {
            self.print_non_ascii_escaped(s, NonAsciiEscape::Identifier);
            self.need_space_before_identifier = self.code.len();
        }
    }

    /// Print `s`, replacing every non-ASCII character with an escape sequence according to
    /// `mode` (see [NonAsciiEscape]). ASCII runs are copied through unchanged, except that
    /// `</script` is escaped in [NonAsciiEscape::TemplateRaw] mode like everywhere else
    /// template text is printed.
    #[cold]
    pub(crate) fn print_non_ascii_escaped(&mut self, s: &str, mode: NonAsciiEscape) {
        let raw = mode != NonAsciiEscape::Identifier;
        let mut start = 0;
        for (i, ch) in s.char_indices() {
            if ch.is_ascii() {
                continue;
            }
            // In raw text (regex source, template raw) the character may itself be the
            // target of a backslash: an identity escape `\é` in a non-`u` regex, a
            // NonEscapeCharacter `\é` or a LineContinuation `\<LS>` in a template. Emitting
            // `\uXXXX` after that backslash would produce `\\uXXXX` — an escaped backslash
            // followed by literal text — so the backslash is consumed here instead: `\é` and
            // `\u00E9` mean the same in both grammars.
            let mut end = i;
            let mut escaped = false;
            if raw {
                let backslashes =
                    s.as_bytes()[start..i].iter().rev().take_while(|&&b| b == b'\\').count();
                escaped = backslashes % 2 == 1;
                if escaped {
                    end = i - 1;
                }
            }
            if start < end {
                if mode == NonAsciiEscape::TemplateRaw {
                    self.print_str_escaping_script_close_tag(&s[start..end]);
                } else {
                    self.code.print_str(&s[start..end]);
                }
            }
            start = i + ch.len_utf8();
            // A LineContinuation (`\` + LS/PS) stays a LineContinuation, spelled with LF: it
            // contributes nothing to the cooked value either way, and keeping a continuation in
            // place means the surrounding characters still lex the same (`$\<LS>{`, `\0\<LS>1`).
            let line_continuation = escaped
                && matches!(mode, NonAsciiEscape::TemplateRaw | NonAsciiEscape::Directive)
                && matches!(ch, '\u{2028}' | '\u{2029}');
            if line_continuation {
                self.print_str("\\\n");
                continue;
            }
            match mode {
                NonAsciiEscape::RegExp => self.print_unicode_escape_utf16(ch),
                NonAsciiEscape::Identifier
                | NonAsciiEscape::TemplateRaw
                | NonAsciiEscape::Directive => self.print_unicode_escape(ch),
            }
        }
        if start < s.len() {
            if mode == NonAsciiEscape::TemplateRaw {
                self.print_str_escaping_script_close_tag(&s[start..]);
            } else {
                self.code.print_str(&s[start..]);
            }
        }
    }

    /// Print `ch` as `\uXXXX`, or as `\u{X…}` above the BMP (ES2015 code point escape:
    /// valid in string literals, template literals and identifier names).
    #[inline]
    pub(crate) fn print_unicode_escape(&mut self, ch: char) {
        if let Ok(unit) = u16::try_from(ch as u32) {
            self.print_u16_escape(unit);
        } else {
            self.print_code_point_escape(ch as u32);
        }
    }

    /// Print `ch` as `\uXXXX`, or as an escaped UTF-16 surrogate pair above the BMP. Used in
    /// regular expression source, where `\u{…}` requires the `u`/`v` flag. Surrogate pair
    /// escapes preserve the original character's matching behavior under the pattern's flags.
    #[inline]
    fn print_unicode_escape_utf16(&mut self, ch: char) {
        let mut units = [0u16; 2];
        for unit in ch.encode_utf16(&mut units) {
            self.print_u16_escape(*unit);
        }
    }

    #[inline]
    fn print_code_point_escape(&mut self, cp: u32) {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        self.print_str("\\u{");
        let mut started = false;
        for shift in (0..8).rev() {
            let nibble = (cp >> (shift * 4)) & 0xF;
            if nibble != 0 || started || shift == 0 {
                started = true;
                self.print_ascii_byte(HEX[nibble as usize]);
            }
        }
        self.print_ascii_byte(b'}');
    }

    #[inline]
    fn print_u16_escape(&mut self, unit: u16) {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let bytes = [
            b'\\',
            b'u',
            HEX[(unit >> 12) as usize & 0xF],
            HEX[(unit >> 8) as usize & 0xF],
            HEX[(unit >> 4) as usize & 0xF],
            HEX[unit as usize & 0xF],
        ];
        // SAFETY: all 6 bytes are ASCII
        unsafe { self.code.print_bytes_unchecked(&bytes) };
    }

    /// Prints a template literal quasi. During minification, redundant dollar escapes are removed
    /// from untagged quasis.
    /// Invisible characters are escaped in untagged templates. [CodegenOptions::ascii_only]
    /// also escapes other non-ASCII characters in untagged templates.
    #[inline]
    pub(crate) fn print_template_quasi_raw(&mut self, raw: &str, tagged: bool) {
        let mut start = 0;
        if self.options.minify && !tagged {
            let bytes = raw.as_bytes();
            for (index, _) in raw.match_indices("\\$") {
                // Keep escapes which prevent interpolation.
                if bytes.get(index + 2) == Some(&b'{') {
                    continue;
                }

                // Keep backslashes which are themselves escaped.
                let preceding_backslashes =
                    bytes[..index].iter().rev().take_while(|&&b| b == b'\\').count();
                if preceding_backslashes % 2 != 0 {
                    continue;
                }

                // The preserved chunk ends with an even backslash run, and the next starts
                // with `$`, so printing them separately preserves escape handling.
                self.print_template_quasi_raw_chunk(&raw[start..index], tagged);
                start = index + 1;
            }
        }
        self.print_template_quasi_raw_chunk(&raw[start..], tagged);
    }

    #[inline]
    fn print_template_quasi_raw_chunk(&mut self, raw: &str, tagged: bool) {
        const CHUNK_LEN: usize = 16;

        fn template_escape(rest: &[u8]) -> Option<(&'static str, usize)> {
            let replacement = match rest {
                [0x00, b'0'..=b'9', ..] => "\\x00",
                [0x00, ..] => "\\0",
                [0x07, ..] => "\\x07",
                [0x08, ..] => "\\b",
                [0x0C, ..] => "\\f",
                [0x1B, ..] => "\\x1B",
                _ => return invisible_escape(rest),
            };
            Some((replacement, 1))
        }

        if tagged {
            self.print_str_escaping_script_close_tag(raw);
            return;
        }

        let ascii_only = self.options.ascii_only;
        let print_raw = |printer: &mut Self, text: &str| {
            if ascii_only && !text.is_ascii() {
                printer.print_non_ascii_escaped(text, NonAsciiEscape::TemplateRaw);
            } else {
                printer.code.print_str(text);
            }
        };

        let bytes = raw.as_bytes();
        let mut start = 0;
        let mut print_escapes = |printer: &mut Self, from: usize, to: usize| {
            for index in from..to {
                let rest = &bytes[index..];
                let (replacement, len) = match rest[0] {
                    b'<' if rest.len() >= 8 && is_script_close_tag(&rest[..8]) => ("<\\/", 2),
                    0x00 | 0x07 | 0x08 | 0x0B | 0x0C | 0x1B | 0xC2 | 0xE2 | 0xEF => {
                        let Some(escape) = template_escape(rest) else { continue };
                        // An odd run of preceding backslashes makes this character part of an
                        // existing escape or line continuation.
                        let backslashes =
                            bytes[..index].iter().rev().take_while(|&&b| b == b'\\').count();
                        if backslashes % 2 != 0 {
                            continue;
                        }
                        escape
                    }
                    _ => continue,
                };
                print_raw(printer, &raw[start..index]);
                printer.print_str(replacement);
                start = index + len;
            }
        };

        // Search in fixed-size chunks so the compiler can vectorize the candidate checks.
        // For lead byte 0xE2, the filter admits third bytes 0x8B, 0xA8, and 0xA9.
        // The scalar scan checks the full UTF-8 sequence.
        let (chunks, _) = bytes[..bytes.len().saturating_sub(2)].as_chunks::<CHUNK_LEN>();
        let (third_bytes, _) = bytes.get(2..).unwrap_or_default().as_chunks::<CHUNK_LEN>();
        for (chunk_index, (chunk, third)) in chunks.iter().zip(third_bytes).enumerate() {
            let mut candidates = 0;
            for i in 0..CHUNK_LEN {
                let byte = chunk[i];
                let last = third[i];
                candidates |= u8::from(is_ascii_template_escape_candidate(byte))
                    | u8::from(byte == 0xC2)
                    | u8::from(byte == 0xEF)
                    | (u8::from(byte == 0xE2)
                        & (u8::from(last == 0x8B) | u8::from(last & 0xFE == 0xA8)));
            }
            if candidates != 0 {
                let from = chunk_index * CHUNK_LEN;
                cold_branch(|| print_escapes(self, from, from + CHUNK_LEN));
            }
        }
        print_escapes(self, chunks.len() * CHUNK_LEN, bytes.len());
        print_raw(self, &raw[start..]);
    }

    /// Print a directive's raw string text, escaping non-ASCII characters under
    /// [CodegenOptions::ascii_only].
    #[inline]
    pub(crate) fn print_directive_raw(&mut self, raw: &str) {
        if !self.options.ascii_only || raw.is_ascii() {
            self.code.print_str(raw);
        } else {
            self.print_non_ascii_escaped(raw, NonAsciiEscape::Directive);
        }
    }

    /// Print a regular expression's pattern source, escaping non-ASCII characters under
    /// [CodegenOptions::ascii_only].
    #[inline]
    pub(crate) fn print_regex_pattern(&mut self, pattern: &str) {
        if !self.options.ascii_only || pattern.is_ascii() {
            self.code.print_str(pattern);
        } else {
            self.print_non_ascii_escaped(pattern, NonAsciiEscape::RegExp);
        }
    }

    /// Push str into the buffer, escaping `</script` to `<\/script`.
    #[inline]
    pub fn print_str_escaping_script_close_tag(&mut self, s: &str) {
        // `</script` will be very rare. So we try to make the search as quick as possible by:
        // 1. Searching for `<` first, and only checking if followed by `/script` once `<` is found.
        // 2. Searching longer strings for `<` in chunks of 16 bytes using SIMD, and only doing the
        //    more expensive byte-by-byte search once a `<` is found.

        let bytes = s.as_bytes();
        let mut consumed = 0;

        // Search range of bytes for `</script`, byte by byte.
        //
        // Bytes between `ptr` and `last_ptr` (inclusive) are searched for `<`.
        // If `<` is found, the following 7 bytes are checked to see if they're `/script`.
        //
        // Requirements for the closure below:
        // * `ptr` and `last_ptr` must be within bounds of `bytes`.
        // * `last_ptr` must be greater or equal to `ptr`.
        // * `last_ptr` must be no later than 8 bytes before end of string.
        //   i.e. safe to read 8 bytes at `end_ptr`.
        let mut search_bytes = |mut ptr: *const u8, last_ptr| {
            loop {
                // SAFETY: `ptr` is always less than or equal to `last_ptr`.
                // `last_ptr` is within bounds of `bytes`, so safe to read a byte at `ptr`.
                let byte = unsafe { *ptr.as_ref_unchecked() };
                if byte == b'<' {
                    // SAFETY: `ptr <= last_ptr`, and `last_ptr` points to no later than
                    // 8 bytes before end of string, so safe to read 8 bytes from `ptr`
                    let slice = unsafe { slice::from_raw_parts(ptr, 8) };
                    if is_script_close_tag(slice) {
                        // Push str up to and including `<`. Skip `/`. Write `\/` instead.
                        // SAFETY:
                        // `consumed` is initially 0, and only updated below to be after `/`,
                        // so in bounds, and on a UTF-8 char boundary.
                        // `index` is on `<`, so `index + 1` is in bounds and a UTF-8 char boundary.
                        // `consumed` is always less than `index + 1` as it's set on a previous round.
                        unsafe {
                            let index = ptr.offset_from_unsigned(bytes.as_ptr());
                            let before = bytes.get_unchecked(consumed..=index);
                            self.code.print_bytes_unchecked(before);

                            // Set `consumed` to after `/`
                            consumed = index + 2;
                        }
                        self.print_str("\\/");
                        // Note: We could advance `ptr` by 8 bytes here to skip over `</script`,
                        // but this branch will be very rarely taken, so it's better to keep it simple
                    }
                }

                if ptr == last_ptr {
                    break;
                }
                // SAFETY: `ptr` is less than `last_ptr`, which is in bounds, so safe to increment `ptr`
                ptr = unsafe { ptr.add(1) };
            }
        };

        // Search string in chunks of 16 bytes
        let (chunks, last_chunk) = bytes.as_chunks::<16>();
        for (chunk_index, chunk) in chunks.iter().enumerate() {
            // Compiler vectorizes this loop to a few SIMD ops
            let mut contains_lt = false;
            for &byte in chunk {
                if byte == b'<' {
                    contains_lt = true;
                }
            }

            if contains_lt {
                // Chunk contains at least one `<`.
                // Find them, and check if they're the start of `</script`.
                //
                // SAFETY: `index` is byte index of start of chunk.
                // We search bytes starting with first byte of chunk, and ending with last byte of chunk.
                // i.e. `index` to `index + 15` (inclusive).
                // If this chunk is towards the end of the string, reduce the range of bytes searched
                // so the last byte searched has at least 7 further bytes after it.
                // i.e. safe to read 8 bytes at `last_ptr`.
                cold_branch(|| unsafe {
                    let index = chunk_index * 16;
                    let remaining_bytes = bytes.len() - index;
                    let last_offset = cmp::min(remaining_bytes - 8, 15);
                    let ptr = bytes.as_ptr().add(index);
                    let last_ptr = ptr.add(last_offset);
                    search_bytes(ptr, last_ptr);
                });
            }
        }

        // Search last chunk byte-by-byte.
        // Skip this if less than 8 bytes remaining, because less than 8 bytes can't contain `</script`.
        if last_chunk.len() >= 8 {
            let ptr = last_chunk.as_ptr();
            // SAFETY: `last_chunk.len() >= 8`, so `- 8` cannot wrap.
            // `last_chunk.as_ptr().add(last_chunk.len() - 8)` is in bounds of `last_chunk`.
            let last_ptr = unsafe { ptr.add(last_chunk.len() - 8) };
            search_bytes(ptr, last_ptr);
        }

        // SAFETY: `consumed` is either 0, or after `/`, so on a UTF-8 char boundary, and in bounds
        unsafe {
            let remaining = bytes.get_unchecked(consumed..);
            self.code.print_bytes_unchecked(remaining);
        }
    }

    /// Print a single [`Expression`], adding it to the code generator's
    /// internal buffer. Unlike [`Codegen::build`], this does not consume `self`.
    #[inline]
    pub fn print_expression(&mut self, expr: &Expression<'_>) {
        expr.print_expr(self, Precedence::Lowest, Context::empty());
    }

    /// Print a string as a JavaScript string literal.
    pub fn print_string(&mut self, s: &str) {
        self.print_string_impl(s.into(), false);
    }
}

// Private APIs
impl<'a> Codegen<'a> {
    #[inline]
    fn code(&self) -> &CodeBuffer {
        &self.code
    }

    #[inline]
    fn code_len(&self) -> usize {
        self.code().len()
    }

    #[inline]
    fn print_soft_space(&mut self) {
        if !self.options.minify {
            self.print_ascii_byte(b' ');
        }
    }

    #[inline]
    fn print_hard_space(&mut self) {
        self.print_ascii_byte(b' ');
    }

    #[inline]
    fn print_soft_newline(&mut self) {
        if !self.options.minify {
            self.print_ascii_byte(b'\n');
        }
    }

    #[inline]
    fn print_hard_newline(&mut self) {
        self.print_ascii_byte(b'\n');
    }

    #[inline]
    fn print_semicolon(&mut self) {
        self.print_ascii_byte(b';');
    }

    #[inline]
    fn print_comma(&mut self) {
        self.print_ascii_byte(b',');
    }

    #[inline]
    fn print_comma_and_soft_space(&mut self) {
        if self.options.minify {
            self.print_comma();
        } else {
            self.print_str(", ");
        }
    }

    #[inline]
    fn print_space_before_identifier(&mut self) {
        let Some(byte) = self.last_byte() else { return };

        let force_print_space = self.need_space_before_identifier == self.code.len();
        let last_byte_is_ident = IDENT_BYTES.0[byte as usize];
        if force_print_space || last_byte_is_ident {
            self.print_hard_space();
        }
    }

    #[inline]
    fn last_byte(&self) -> Option<u8> {
        self.code.last_byte()
    }

    #[inline]
    fn indent(&mut self) {
        if !self.options.minify {
            self.indent += 1;
        }
    }

    #[inline]
    fn dedent(&mut self) {
        if !self.options.minify {
            self.indent -= 1;
        }
    }

    #[inline]
    fn enter_class(&mut self) {
        let class_id = self.next_class_id;
        self.next_class_id = ClassId::from_usize(self.next_class_id.index() + 1);
        self.class_stack.push(class_id);
    }

    #[inline]
    fn exit_class(&mut self) {
        self.class_stack.pop();
    }

    #[inline]
    fn current_class_ids(&self) -> impl ExactSizeIterator<Item = ClassId> {
        self.class_stack.iter().rev().copied()
    }

    fn print_restricted_argument(
        &mut self,
        expr: &Expression<'_>,
        precedence: Precedence,
        ctx: Context,
    ) {
        if self.comments.is_empty() {
            expr.print_expr(self, precedence, ctx);
            return;
        }
        let previous = self.restricted_argument;
        self.restricted_argument = RestrictedArgument::Unwrapped(self.code_len());
        match expr {
            Expression::ParenthesizedExpression(_) => {
                self.print_inline_leading_comments(expr.node_id());
            }
            // A multiline PURE annotation already wraps the call. Keep the leading
            // comments inside that pair so they stay attached when reparsed.
            Expression::CallExpression(call)
                if call.pure && self.annotation_breaks_line(call.node_id()) => {}
            Expression::NewExpression(new)
                if new.pure && self.annotation_breaks_line(new.node_id()) => {}
            _ => self.print_leading_comments_before_expression(expr),
        }
        if self.restricted_argument.is_wrapped() {
            self.print_expression(expr);
        } else {
            expr.print_expr(self, precedence, ctx);
        }
        self.print_inline_trailing_comments(expr.node_id());
        if self.restricted_argument.is_wrapped() {
            self.print_ascii_byte(b')');
        }
        self.restricted_argument = previous;
    }

    // An annotation is still trivia. A later comment can introduce a line break
    // before the first token of the restricted argument.
    fn advance_restricted_argument_start(&mut self, previous: usize) {
        if self.restricted_argument.at_start(previous) {
            self.restricted_argument = RestrictedArgument::Unwrapped(self.code_len());
        }
    }

    fn wrap_restricted_argument(&mut self) {
        self.print_ascii_byte(b'(');
        self.restricted_argument = RestrictedArgument::Wrapped;
    }

    #[inline]
    fn wrap<F: FnOnce(&mut Self)>(&mut self, wrap: bool, f: F) {
        if wrap {
            self.print_ascii_byte(b'(');
        }
        f(self);
        if wrap {
            self.print_ascii_byte(b')');
        }
    }

    #[inline]
    fn print_indent(&mut self) {
        if self.options.minify {
            return;
        }
        if self.consume_pending_indent_space() {
            return;
        }
        self.code.print_indent(self.indent as usize);
    }

    /// Comment-printing and inline-statement-body emission set
    /// `print_next_indent_as_space` so the *next* emit becomes a single
    /// space instead of indent — keeping `/* … */ stmt` glued together
    /// and `if (x) bar()` on one line. Returns `true` when a space was
    /// emitted, so callers that *also* want to print indent can skip it.
    #[inline]
    fn consume_pending_indent_space(&mut self) -> bool {
        if self.print_next_indent_as_space {
            self.print_soft_space();
            self.print_next_indent_as_space = false;
            true
        } else {
            false
        }
    }

    /// Drop the pending-indent-as-space flag without emitting anything. Used
    /// after manual comment handling that already produced the right spacing.
    #[inline]
    fn clear_pending_indent_space(&mut self) {
        self.print_next_indent_as_space = false;
    }

    #[inline]
    fn print_statement_newline(&mut self) {
        if !self.options.minify && self.last_byte() != Some(b'\n') {
            self.print_hard_newline();
        }
    }

    #[inline]
    fn print_semicolon_after_statement(&mut self) {
        if self.options.minify && self.inline_comment_end != self.code_len() {
            self.needs_semicolon = true;
        } else {
            self.print_semicolon();
        }
    }

    #[inline]
    fn print_semicolon_if_needed(&mut self) {
        if self.needs_semicolon {
            self.print_semicolon();
            self.needs_semicolon = false;
        }
    }

    #[inline]
    fn print_ellipsis(&mut self) {
        self.print_str("...");
    }

    #[inline]
    fn print_colon(&mut self) {
        self.print_ascii_byte(b':');
    }

    #[inline]
    fn print_equal(&mut self) {
        self.print_ascii_byte(b'=');
    }

    fn print_curly_braces<F: FnOnce(&mut Self)>(
        &mut self,
        span: Span,
        single_line: bool,
        first: Option<NodeId>,
        op: F,
    ) {
        self.add_source_mapping(span);
        self.print_ascii_byte(b'{');
        if !single_line {
            self.print_newline_before(first);
            self.indent();
        }
        op(self);
        if !single_line {
            self.dedent();
            self.print_indent();
        }
        self.add_source_mapping_block_end(span);
        self.print_ascii_byte(b'}');
    }

    fn print_braced_body(
        &mut self,
        id: NodeId,
        span: Span,
        first: Option<NodeId>,
        print: impl FnOnce(&mut Self),
    ) {
        let dangling = self.take_comments(id, Slot::Dangling);
        self.print_curly_braces(span, first.is_none() && dangling.is_none(), first, |p| {
            print(p);
            if let Some(comments) = dangling {
                p.print_standalone_comments(&comments);
            }
        });
    }

    fn print_empty_body(&mut self, empty: &EmptyStatement, map_semicolon: bool) {
        if self.has_leading_comments(empty.node_id()) {
            self.print_soft_space_before_comments(empty.node_id());
        }
        self.print_inline_leading_comments(empty.node_id());
        if map_semicolon {
            self.add_source_mapping(empty.span);
        }
        self.print_semicolon();
        self.print_statement_trailing_comments(empty.node_id());
    }

    fn print_body(&mut self, stmt: &Statement<'_>, ctx: Context) {
        match stmt {
            Statement::BlockStatement(stmt) => {
                self.print_soft_space();
                self.print_block_statement(stmt, ctx);
                self.print_statement_trailing_comments(stmt.node_id());
            }
            Statement::EmptyStatement(empty) => self.print_empty_body(empty, false),
            stmt => {
                // The statement's first token inserts a hard space itself (via
                // `print_space_before_identifier`) when it would merge with a preceding
                // identifier char (e.g. `else`), so `else{...}`/`else++x`/`else[0]` stay
                // tight while `else x` keeps its space.
                self.print_next_indent_as_space = true;
                stmt.gen_statement(self, ctx);
            }
        }
    }

    fn print_block_statement(&mut self, stmt: &BlockStatement<'_>, ctx: Context) {
        self.print_inline_leading_comments(stmt.node_id());
        let first = stmt.body.first().map(GetNodeId::node_id);
        self.print_braced_body(stmt.node_id(), stmt.span, first, |p| {
            p.print_stmts(&stmt.body, ctx);
        });
        self.needs_semicolon = false;
    }

    fn print_stmts(&mut self, stmts: &[Statement<'_>], ctx: Context) {
        if let Some((first, rest)) = stmts.split_first() {
            self.print_semicolon_if_needed();
            first.gen_statement(self, ctx);
            self.print_remaining_stmts(rest, ctx);
        }
    }

    fn print_remaining_stmts(&mut self, stmts: &[Statement<'_>], ctx: Context) {
        for stmt in stmts {
            self.print_semicolon_if_needed();
            self.print_statement(stmt, ctx, true);
        }
        self.print_statement_newline();
    }

    fn print_directives_and_statements(
        &mut self,
        directives: &[Directive<'_>],
        stmts: &[Statement<'_>],
        ctx: Context,
    ) {
        for (i, directive) in directives.iter().enumerate() {
            directive.gen_statement(self, ctx);
            let next = directives
                .get(i + 1)
                .map(GetNodeId::node_id)
                .or_else(|| stmts.first().map(GetNodeId::node_id));
            self.print_newline_before(next);
        }

        let Some((first, rest)) = stmts.split_first() else {
            return;
        };

        // If first statement is a string literal, wrap it in parentheses, to prevent it being parsed as a directive.
        // Only a parenthesized string expression can reach here (a bare one would have been parsed as a directive),
        // so the parentheses have to be printed back.
        //
        // Need to do this regardless of whether or any real directives precede it or not.
        // Parentheses must be retained for any of:
        // * `("use strict");`
        // * `"use asm"; ("use strict");`
        // * `"use server"; "use asm"; ("use strict");`
        //
        // The same hazard exists in minify mode.
        // Usually strings are printed as template literals, which are not parsed as directives.
        // But if the string contains a backtick or `${`, it's printed with `"` or `'` quotes,
        // which *would* be re-parsed as a directive.
        // So in minify mode, force a template literal unless comments need the parentheses.
        // In almost all cases, this is shorter than wrapping in parentheses.
        if let Statement::ExpressionStatement(stmt) = first
            && let expr = stmt.expression.without_parentheses()
            && let Expression::StringLiteral(string) = expr
        {
            // Mirror `ExpressionStatement`'s printer, which this path stands in for
            self.print_leading_comments(stmt.node_id());
            if self.indent > 0 || self.print_next_indent_as_space {
                self.print_indent();
                self.add_source_mapping(stmt.span);
            }
            self.print_non_directive_string(&stmt.expression, string);
            self.print_semicolon_after_statement();
            self.print_statement_trailing_comments(stmt.node_id());
        } else {
            first.gen_statement(self, ctx);
        }

        self.print_remaining_stmts(rest, ctx);
    }

    fn print_non_directive_string(
        &mut self,
        mut expr: &Expression<'_>,
        string: &StringLiteral<'_>,
    ) {
        while let Expression::ParenthesizedExpression(paren) = expr {
            if !self.comments.is_empty()
                && (self.has_leading_or_trailing_comments(expr.node_id())
                    || self.has_trailing_comments(paren.expression.node_id()))
            {
                self.print_commented_string(expr, string);
                return;
            }
            expr = &paren.expression;
        }
        if self.options.minify && !self.has_trailing_comments(string.node_id()) {
            self.print_inline_leading_comments(string.node_id());
            self.print_string_literal_as_template(string);
        } else {
            self.print_ascii_byte(b'(');
            self.print_commented_string(expr, string);
            self.print_ascii_byte(b')');
        }
    }

    fn print_commented_string(&mut self, expr: &Expression<'_>, string: &StringLiteral<'_>) {
        self.print_inline_leading_comments(expr.node_id());
        if let Expression::ParenthesizedExpression(paren) = expr {
            self.print_ascii_byte(b'(');
            self.print_commented_string(&paren.expression, string);
            self.print_ascii_byte(b')');
        } else {
            self.print_string_literal(string, /* allow_backtick */ false);
        }
        self.print_inline_trailing_comments(expr.node_id());
    }

    #[inline]
    fn print_list<T: Gen>(&mut self, items: &[T], ctx: Context) {
        let Some((first, rest)) = items.split_first() else {
            return;
        };
        first.print(self, ctx);
        for item in rest {
            self.print_comma_and_soft_space();
            item.print(self, ctx);
        }
    }

    fn print_multiline_list<T: Gen>(&mut self, items: &[T], ctx: Context) {
        for (index, item) in items.iter().enumerate() {
            if index != 0 {
                self.print_comma();
            }
            self.print_soft_newline();
            self.print_indent();
            item.print(self, ctx);
        }
    }

    #[inline]
    fn print_member_object(&mut self, object: &Expression<'_>, ctx: Context) {
        self.print_chain_operand(object, ctx.intersection(Context::FORBID_CALL));
    }

    // Comments can only be consumed while printing an operand. If it has none now,
    // there is no need to check for trailing comments again after printing it.
    #[inline]
    fn print_chain_operand(&mut self, expr: &Expression<'_>, ctx: Context) {
        if self.operand_has_comments(expr) {
            self.print_commented_call_operand(expr, Precedence::Postfix, ctx);
            self.print_inline_trailing_comments(expr.node_id());
        } else {
            // These operands end in a name, so they never need a postfix mapping.
            match expr {
                Expression::Identifier(ident) => ident.print(self, ctx),
                Expression::ThisExpression(this) => this.print(self, ctx),
                Expression::StaticMemberExpression(member) => {
                    member.gen_expr(self, Precedence::Postfix, ctx);
                }
                _ => expr.print_expr(self, Precedence::Postfix, ctx),
            }
        }
    }

    #[inline]
    fn operand_has_comments(&self, expr: &Expression<'_>) -> bool {
        !self.comments.is_empty()
            && (matches!(expr, Expression::ParenthesizedExpression(_))
                || self.has_leading_or_trailing_comments(expr.node_id()))
    }

    #[inline]
    fn print_call_operand(&mut self, expr: &Expression<'_>, precedence: Precedence, ctx: Context) {
        if self.operand_has_comments(expr) {
            self.print_commented_call_operand(expr, precedence, ctx);
        } else {
            expr.print_expr(self, precedence, ctx);
        }
    }

    #[cold]
    fn print_commented_call_operand(
        &mut self,
        expr: &Expression<'_>,
        precedence: Precedence,
        ctx: Context,
    ) {
        let needs_parens = match expr {
            Expression::SequenceExpression(_) | Expression::ConditionalExpression(_) => {
                precedence >= expr.precedence()
            }
            Expression::ChainExpression(_) => precedence >= Precedence::Postfix,
            Expression::CallExpression(_) => precedence == Precedence::New,
            Expression::ParenthesizedExpression(paren) => matches!(
                paren.expression,
                Expression::TSAsExpression(_) | Expression::TSSatisfiesExpression(_)
            ),
            _ => false,
        };
        if self.has_expression_leading_comment(expr)
            || (needs_parens && self.has_trailing_comments(expr.node_id()))
        {
            self.print_ascii_byte(b'(');
            self.print_leading_comments_before_expression(expr);
            let inner = if let Expression::ParenthesizedExpression(paren) = expr {
                &paren.expression
            } else {
                expr
            };
            inner.print_expr(self, Precedence::Lowest, Context::empty());
            self.print_inline_trailing_comments(inner.node_id());
            self.print_ascii_byte(b')');
            return;
        }
        expr.print_expr(self, precedence, ctx);
    }

    fn print_arguments(
        &mut self,
        id: NodeId,
        span: Span,
        arguments: &[Argument<'_>],
        quoted_argument: Option<usize>,
        ctx: Context,
    ) {
        self.print_ascii_byte(b'(');

        let multiline = !self.comments.is_empty()
            && (self.has_dangling_comments(id)
                || arguments
                    .iter()
                    .any(|item| self.has_leading_or_trailing_comments(item.node_id())));
        if !multiline && quoted_argument.is_none() {
            // The scan above ruled out comments on each argument. Spread and parentheses
            // can have comments on the inner expression. JSX and assignments (including
            // those inside yield) have their own printing or precedence rules.
            for (index, argument) in arguments.iter().enumerate() {
                if index != 0 {
                    self.print_comma_and_soft_space();
                }
                match argument {
                    // An opening parenthesis or comma already separates the name.
                    Argument::Identifier(ident) => {
                        let name = self.get_identifier_reference_name(ident);
                        self.add_source_mapping_for_name(ident.span, name);
                        self.print_name(name);
                    }
                    Argument::NumericLiteral(num) => {
                        num.gen_expr(self, Precedence::Comma, Context::empty());
                    }
                    Argument::StringLiteral(lit) => lit.print(self, Context::empty()),
                    Argument::ObjectExpression(obj) => {
                        obj.gen_expr(self, Precedence::Comma, Context::empty());
                    }
                    Argument::SpreadElement(_)
                    | Argument::JSXElement(_)
                    | Argument::JSXFragment(_)
                    | Argument::ParenthesizedExpression(_)
                    | Argument::YieldExpression(_)
                    | Argument::AssignmentExpression(_) => argument.print(self, ctx),
                    _ => argument.to_expression().print_expr(
                        self,
                        Precedence::Comma,
                        Context::empty(),
                    ),
                }
            }
        } else {
            self.print_multiline_or_quoted_arguments(
                id,
                arguments,
                quoted_argument,
                ctx,
                multiline,
            );
        }
        // End mapping at the gen position OF `)`, not past it. Matches
        // esbuild/Babel and avoids shadowing the next AST node's start.
        self.add_source_mapping_end(span);
        self.print_ascii_byte(b')');
    }

    #[cold]
    fn print_multiline_or_quoted_arguments(
        &mut self,
        id: NodeId,
        arguments: &[Argument<'_>],
        quoted_argument: Option<usize>,
        ctx: Context,
        multiline: bool,
    ) {
        let dangling = self.take_comments(id, Slot::Dangling);
        if multiline {
            self.indent();
        }
        for (index, item) in arguments.iter().enumerate() {
            if multiline {
                if matches!(item, Argument::SequenceExpression(_))
                    || item.as_expression().is_some_and(comment::is_pife_function)
                {
                    self.print_argument_indent();
                } else {
                    self.print_argument_start(item.node_id());
                }
            }
            if quoted_argument == Some(index)
                && let Argument::StringLiteral(lit) = item
            {
                self.print_string_literal(lit, false);
            } else {
                // Without parentheses the trailing comment would attach to the type on reparse.
                let wrap = dangling.is_some()
                    && index + 1 == arguments.len()
                    && matches!(
                        item,
                        Argument::TSAsExpression(_) | Argument::TSSatisfiesExpression(_)
                    );
                self.wrap(wrap, |p| item.print(p, ctx));
            }
            if index + 1 < arguments.len() {
                self.print_argument_separator(item.node_id());
            } else if multiline {
                self.print_trailing_comments(item.node_id());
            }
        }
        if multiline {
            if let Some(comments) = dangling {
                self.print_standalone_comments(&comments);
            } else if self.last_byte() != Some(b'\n') {
                self.print_soft_newline();
            }
            self.dedent();
            self.print_indent();
        }
    }

    fn print_argument_start(&mut self, id: NodeId) {
        if let Some(comments) = self.take_comments(id, Slot::Leading) {
            self.print_standalone_comments(&comments);
        }
        self.print_argument_indent();
    }

    fn print_argument_indent(&mut self) {
        if self.last_byte() != Some(b'\n') {
            self.print_soft_newline();
        }
        self.print_indent();
    }

    /// A component reference in JSX position (`<Foo/>`, `<Foo.Bar/>`). JSX names have no escape
    /// syntax, so — unlike [`IdentifierReference`] elsewhere — the (possibly renamed) name is
    /// printed verbatim even under `ascii_only`.
    fn print_jsx_identifier_reference(&mut self, ident: &IdentifierReference<'_>) {
        let name = self.get_identifier_reference_name(ident);
        self.add_source_mapping_for_name(ident.span, name);
        self.print_str(name);
    }

    #[inline]
    fn get_identifier_reference_name(&self, reference: &IdentifierReference<'a>) -> &'a str {
        if let Some(scoping) = &self.scoping
            && let Some(reference_id) = reference.reference_id.get()
            && let Some(name) = scoping.get_reference_name(reference_id)
        {
            // SAFETY: Hack the lifetime to be part of the allocator.
            return unsafe { std::mem::transmute_copy(&name) };
        }
        reference.name.as_str()
    }

    #[inline]
    fn get_binding_identifier_name(&self, ident: &BindingIdentifier<'a>) -> &'a str {
        if let Some(scoping) = &self.scoping
            && let Some(symbol_id) = ident.symbol_id.get()
        {
            let name = scoping.symbol_name(symbol_id);
            // SAFETY: Hack the lifetime to be part of the allocator.
            return unsafe { std::mem::transmute_copy(&name) };
        }
        ident.name.as_str()
    }

    #[inline]
    fn get_label_name(&self, label: &LabelIdentifier<'a>) -> &'a str {
        if let Some(scoping) = &self.scoping
            && let Some(label_id) = label.label_id.get()
        {
            let name = scoping.label_name(label_id);
            // SAFETY: Hack the lifetime to be part of the allocator.
            return unsafe { std::mem::transmute_copy(&name) };
        }
        label.name.as_str()
    }

    fn print_space_before_operator(&mut self, next: Operator) {
        if self.prev_op_end != self.code.len() {
            return;
        }
        let Some(prev) = self.prev_op else { return };
        // "+ + y" => "+ +y"
        // "+ ++ y" => "+ ++y"
        // "x + + y" => "x+ +y"
        // "x ++ + y" => "x+++y"
        // "x + ++ y" => "x+ ++y"
        // "< ! --" => "<! --"
        // Note: `a-- > b` does not need a space (`a-->b` is `(a--) > b`); `-->` is
        // only an HTML close comment at the start of a line, and a postfix `--`
        // always has an operand before it.
        let bin_op_add = Operator::Binary(BinaryOperator::Addition);
        let bin_op_sub = Operator::Binary(BinaryOperator::Subtraction);
        let un_op_pos = Operator::Unary(UnaryOperator::UnaryPlus);
        let un_op_pre_inc = Operator::Update(UpdateOperator::Increment);
        let un_op_neg = Operator::Unary(UnaryOperator::UnaryNegation);
        let un_op_pre_dec = Operator::Update(UpdateOperator::Decrement);
        let un_op_not = Operator::Unary(UnaryOperator::LogicalNot);
        if ((prev == bin_op_add || prev == un_op_pos)
            && (next == bin_op_add || next == un_op_pos || next == un_op_pre_inc))
            || ((prev == bin_op_sub || prev == un_op_neg)
                && (next == bin_op_sub || next == un_op_neg || next == un_op_pre_dec))
            || (prev == un_op_not
                && next == un_op_pre_dec
                // `prev == UnaryOperator::LogicalNot` which means last byte is ASCII,
                // and therefore previous character is 1 byte from end of buffer
                && self.code.peek_nth_byte_back(1) == Some(b'<'))
            // `a! == b`: keep the non-null `!` from gluing to `=` as `!=`/`!==`.
            || (prev == un_op_not
                && matches!(
                    next,
                    Operator::Binary(BinaryOperator::Equality | BinaryOperator::StrictEquality)
                ))
        {
            self.print_hard_space();
        }
    }

    fn print_non_negative_float(&mut self, num: f64) {
        with_number_literal(num, |literal| {
            self.print_str(literal);
            if !literal.bytes().any(|b| matches!(b, b'.' | b'e' | b'x')) {
                self.need_space_before_dot = self.code_len();
            }
        });
    }

    fn print_decorators(&mut self, decorators: &[Decorator<'_>], ctx: Context) {
        for decorator in decorators {
            decorator.print(self, ctx);
            // Only separate from the following token when the decorator ends in an
            // identifier char (`@dec class`); `@dec() class` can be `@dec()class`.
            self.print_soft_space_after_comments();
            self.print_space_before_identifier();
        }
    }

    #[cfg(feature = "sourcemap")]
    fn add_unmapped_source_mapping(&mut self) {
        if let Some(builder) = self.sourcemap_builder.as_mut() {
            builder.add_unmapped_source_mapping(self.code.as_bytes());
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_unmapped_source_mapping(&mut self) {}

    #[cfg(feature = "sourcemap")]
    fn add_source_mapping(&mut self, span: Span) {
        if let Some(sourcemap_builder) = self.sourcemap_builder.as_mut()
            && !span.is_empty()
        {
            sourcemap_builder.add_source_mapping(self.code.as_bytes(), span.start, None);
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_source_mapping(&mut self, _span: Span) {}

    /// Like [`Self::add_source_mapping_end`], for the `}` closing a block or a function, class or
    /// module body. A generated block, such as a bundler's module wrapper, ends the source range
    /// instead, so its `}` does not inherit the mapping of the last statement inside it.
    fn add_source_mapping_block_end(&mut self, span: Span) {
        if span.is_empty() {
            self.add_unmapped_source_mapping();
        } else {
            self.add_source_mapping_end(span);
        }
    }

    #[cfg(feature = "sourcemap")]
    fn add_source_mapping_end(&mut self, span: Span) {
        if let Some(sourcemap_builder) = self.sourcemap_builder.as_mut()
            && !span.is_empty()
        {
            // Map the last source character in the span, not its exclusive end.
            // Skip the mapping if the emitted closing delimiter has no corresponding source byte.
            let end = span.end - 1;
            if let Some(source_text) = self.source_text {
                #[expect(clippy::cast_possible_truncation)]
                if end >= source_text.len() as u32 {
                    return;
                }
            }
            sourcemap_builder.add_source_mapping(self.code.as_bytes(), end, None);
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_source_mapping_end(&mut self, _span: Span) {}

    /// A postfix operand ending in `)` or `]` (a call or index result) leaves no
    /// trailing identifier for a source-map consumer to anchor on, so the chain
    /// punctuation after it (`.`/`[`/`(`/`` ` ``) would be unmapped and V8 would
    /// resolve the stack frame one column too far left — the off-by-one in
    /// `f(a)(b)` and `expect(x).resolves`. Map that punctuation back to the
    /// operand's `span.end`. Called from `print_expr`, mirroring how Babel and TSC
    /// give every node a trailing end-mapping. Synthesized nodes whose `span.end`
    /// has no source byte are skipped.
    #[cfg(feature = "sourcemap")]
    #[inline]
    fn add_source_mapping_after_postfix(&mut self, span: Span, precedence: Precedence) {
        #[inline(never)]
        fn add_mapping(
            sourcemap_builder: &mut SourcemapBuilder<'_>,
            output: &[u8],
            source_text: Option<&str>,
            span: Span,
        ) {
            if !span.is_empty()
                && matches!(output.last(), Some(b')' | b']'))
                && source_text.is_none_or(|src| (span.end as usize) < src.len())
            {
                sourcemap_builder.add_source_mapping(output, span.end, None);
            }
        }

        if precedence == Precedence::Postfix
            && let Some(sourcemap_builder) = self.sourcemap_builder.as_mut()
        {
            add_mapping(sourcemap_builder, self.code.as_bytes(), self.source_text, span);
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_source_mapping_after_postfix(&mut self, _span: Span, _precedence: Precedence) {}

    #[cfg(feature = "sourcemap")]
    fn add_source_mapping_for_name(&mut self, span: Span, name: &str) {
        if let Some(sourcemap_builder) = self.sourcemap_builder.as_mut()
            && !span.is_empty()
        {
            sourcemap_builder.add_source_mapping_for_name(self.code.as_bytes(), span, name);
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_source_mapping_for_name(&mut self, _span: Span, _name: &str) {}

    /// Add a mapping for a private identifier, printed as `#` followed by `name`.
    #[cfg(feature = "sourcemap")]
    fn add_source_mapping_for_private_name(&mut self, span: Span, name: &str) {
        if let Some(sourcemap_builder) = self.sourcemap_builder.as_mut()
            && !span.is_empty()
        {
            sourcemap_builder.add_source_mapping_for_private_name(self.code.as_bytes(), span, name);
        }
    }

    #[cfg(not(feature = "sourcemap"))]
    #[inline]
    #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self)]
    fn add_source_mapping_for_private_name(&mut self, _span: Span, _name: &str) {}
}

#[inline]
#[expect(clippy::needless_bitwise_bool, reason = "Evaluate every comparison for vectorization")]
fn is_ascii_template_escape_candidate(byte: u8) -> bool {
    (byte == b'<')
        | (byte == 0x00)
        | (byte == 0x07)
        | ((byte & !0x04) == 0x08)
        | ((byte & !0x10) == 0x0B)
}

#[cfg(test)]
mod tests {
    #[test]
    fn ascii_template_escape_candidates() {
        for byte in [0x00, 0x07, 0x08, 0x0B, 0x0C, 0x1B, b'<'] {
            assert!(
                super::is_ascii_template_escape_candidate(byte),
                "missing candidate {byte:#04x}"
            );
        }
    }
}
