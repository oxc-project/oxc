//! Convert UTF-8 span offsets to UTF-16.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Comment, Program};
use oxc_span::Span;
use oxc_syntax::module_record::{ModuleRecord, VisitMutModuleRecord};

mod converter;
mod translation;
mod visit;

pub use converter::Utf8ToUtf16Converter;

use converter::StrCopier;
use translation::{Translation, build_translations, first_non_ascii};

/// Conversion table of UTF-8 span offsets to UTF-16.
pub struct Utf8ToUtf16 {
    translations: Vec<Translation>,
    /// Offset of first non-ASCII byte in source text, relative to start of source text.
    /// Length of source text if it's all ASCII.
    first_non_ascii_offset: u32,
    /// Offset of end of last non-ASCII character in source text, relative to start of source text.
    /// 0 if source text is all ASCII.
    last_non_ascii_char_end_offset: u32,
    /// Address of UTF-8 offset 0.
    /// Start of source text, minus the length of any prefix which was trimmed off it.
    /// Used to locate strings in source text. Never dereferenced.
    source_start_addr: usize,
    /// UTF-8 offset of end of source text.
    source_end_offset: usize,
}

impl Utf8ToUtf16 {
    /// Create new [`Utf8ToUtf16`] conversion table from source text.
    pub fn new(source_text: &str) -> Self {
        let mut translations = Vec::with_capacity(16);

        translations.push(Translation { utf8_offset: 0, utf16_difference: 0 });

        build_translations(source_text, &mut translations, 0);

        // If no translations have been added after the first `0, 0` dummy, then source is entirely ASCII.
        // Remove the dummy entry.
        // Therefore, `translations` always has at least 2 entries, if it has any.
        let (first_non_ascii_offset, last_non_ascii_char_end_offset) = if translations.len() == 1 {
            // In conformance tests, force offset conversion to happen on all inputs,
            // even if they are pure ASCII
            if cfg!(feature = "conformance") {
                translations.push(Translation { utf8_offset: u32::MAX, utf16_difference: 0 });
            } else {
                translations.clear();
            }

            // Cannot truncate because source text is less than `u32::MAX` bytes long
            // (bounded by `MAX_LEN`, defined in `oxc_parser`)
            #[expect(clippy::cast_possible_truncation)]
            let source_len = source_text.len() as u32;
            (source_len, 0)
        } else {
            // 1st translation after the dummy is for the first non-ASCII character.
            // Last translation is for the last non-ASCII character, and its `utf8_offset`
            // is the end of that character.
            let first_non_ascii_offset = first_non_ascii(source_text, translations[1].utf8_offset);
            #[expect(clippy::missing_panics_doc, reason = "infallible")]
            let last_non_ascii_char_end_offset = translations.last().unwrap().utf8_offset;
            (first_non_ascii_offset, last_non_ascii_char_end_offset)
        };

        let (source_start_addr, source_end_offset) = source_location(source_text, 0);

        Self {
            translations,
            first_non_ascii_offset,
            last_non_ascii_char_end_offset,
            source_start_addr,
            source_end_offset,
        }
    }

    /// Create new [`Utf8ToUtf16`] conversion table from source text with an offset.
    ///
    /// `offset` is the number of bytes to subtract from UTF-8 offsets before converting to UTF-16.
    /// These bytes should not be part of `source_text` string.
    /// Offsets passed to the converter should be relative to the *untrimmed* source.
    ///
    /// If file starts with a BOM and UTF-16 offsets should be for the source text without the BOM,
    /// pass `source_text` with the BOM trimmed from the start, and `offset` as 3 (length of BOM in UTF-8 bytes).
    pub fn new_with_offset(source_text: &str, offset: u32) -> Self {
        let mut translations = Vec::with_capacity(16);

        translations.push(Translation { utf8_offset: 0, utf16_difference: 0 });
        translations.push(Translation { utf8_offset: offset, utf16_difference: offset });

        build_translations(source_text, &mut translations, offset);

        let first_non_ascii_offset = match translations.get(2) {
            // 1st translation after the 2 above is for the first non-ASCII character
            Some(translation) => first_non_ascii(source_text, translation.utf8_offset - offset),
            // No translations added, so source text is all ASCII.
            // Cannot truncate because source text is less than `u32::MAX` bytes long
            // (bounded by `MAX_LEN`, defined in `oxc_parser`).
            #[expect(clippy::cast_possible_truncation)]
            None => source_text.len() as u32,
        };

        // Last translation is for the last non-ASCII character, and its `utf8_offset` is the end
        // of that character. If source text is all ASCII, last translation is the `offset, offset`
        // entry added above, so this is 0.
        #[expect(clippy::missing_panics_doc, reason = "infallible")]
        let last_non_ascii_char_end_offset = translations.last().unwrap().utf8_offset - offset;

        let (source_start_addr, source_end_offset) = source_location(source_text, offset);

        Self {
            translations,
            first_non_ascii_offset,
            last_non_ascii_char_end_offset,
            source_start_addr,
            source_end_offset,
        }
    }

    /// Get offsets of the first non-ASCII byte in source text, and of the end of the last
    /// non-ASCII character in source text.
    ///
    /// Returns `(first_non_ascii_offset, last_non_ascii_char_end_offset)`.
    /// If source text is all ASCII, returns `(source_text.len(), 0)`.
    ///
    /// Offsets are relative to start of the `source_text` which this [`Utf8ToUtf16`]
    /// was created from. For a [`Utf8ToUtf16`] created with [`new_with_offset`],
    /// `offset` is not added (unlike the UTF-8 offsets which the converter takes).
    ///
    /// [`new_with_offset`]: Self::new_with_offset
    #[inline]
    pub fn non_ascii_offsets(&self) -> (u32, u32) {
        (self.first_non_ascii_offset, self.last_non_ascii_char_end_offset)
    }

    /// Create a [`Utf8ToUtf16Converter`] converter, to convert offsets from UTF-8 to UTF-16.
    ///
    /// The converter is optimized for converting a sequence of offsets in ascending order.
    /// It will also correctly handle offsets in any order, but at a performance cost.
    ///
    /// Returns `None` if the source text is entirely ASCII, and so requires no conversion.
    pub fn converter<'a>(&self) -> Option<Utf8ToUtf16Converter<'_, 'a>> {
        if self.translations.is_empty() {
            None
        } else {
            // SAFETY: `translations` contains at least 2 entries if it's not empty.
            // We just checked it's not empty.
            Some(unsafe { Utf8ToUtf16Converter::new(&self.translations, false, None) })
        }
    }

    /// Create a [`Utf8ToUtf16Converter`] converter for raw transfer.
    ///
    /// As well as converting offsets, the converter copies each string in the AST
    /// which is in the source text, and contains non-ASCII characters, into `allocator`,
    /// and points the AST at the copy. Afterwards, every string in the source text is ASCII.
    ///
    /// Raw transfer's JS-side deserializer relies on this. It slices strings in the source text
    /// from a Latin-1 copy of the source text, which is only correct for ASCII strings.
    ///
    /// The AST must be for the source text which this [`Utf8ToUtf16`] was created from,
    /// in the same place in memory.
    ///
    /// Returns `None` if the source text is entirely ASCII, and so requires no conversion.
    pub fn raw_transfer_converter<'a>(
        &self,
        allocator: &'a Allocator,
    ) -> Option<Utf8ToUtf16Converter<'_, 'a>> {
        if self.translations.is_empty() {
            None
        } else {
            let str_copier = StrCopier {
                allocator,
                source_start_addr: self.source_start_addr,
                source_end_offset: self.source_end_offset,
            };
            // SAFETY: `translations` contains at least 2 entries if it's not empty.
            // We just checked it's not empty.
            Some(unsafe { Utf8ToUtf16Converter::new(&self.translations, false, Some(str_copier)) })
        }
    }

    /// Convert all spans in AST to UTF-16.
    pub fn convert_program(&self, program: &mut Program<'_>) {
        if let Some(mut converter) = self.converter() {
            converter.convert_program(program);
        }
    }

    /// Convert all spans in AST to UTF-16, and copy strings in source text
    /// which contain non-ASCII characters into `allocator`, for raw transfer.
    ///
    /// See [`raw_transfer_converter`] for details.
    ///
    /// [`raw_transfer_converter`]: Self::raw_transfer_converter
    pub fn convert_program_for_raw_transfer<'a>(
        &self,
        program: &mut Program<'a>,
        allocator: &'a Allocator,
    ) {
        if let Some(mut converter) = self.raw_transfer_converter(allocator) {
            converter.convert_program(program);
        }
    }

    /// Convert all spans in AST to UTF-16.
    ///
    /// Additionally, checks that conversion of offsets during traversal via [`Utf8ToUtf16Converter`]
    /// happens in ascending order of offset. Panics if it doesn't.
    ///
    /// This results in the fastest conversion, and [`Utf8ToUtf16Converter`] is designed to ensure that
    /// [`Utf8ToUtf16Converter::convert_offset`] is called with offsets strictly in ascending order.
    /// This should always be the case when the AST has come direct from parser.
    /// It might well not be the case in an AST which has been modified, e.g. by transformer or minifier.
    ///
    /// This method is for use only in conformance tests, and requires `conformance` Cargo feature.
    ///
    /// # Panics
    ///
    /// Panics if offsets are converted out of order.
    #[cfg(feature = "conformance")]
    pub fn convert_program_with_ascending_order_checks(&self, program: &mut Program<'_>) {
        assert!(self.translations.len() >= 2);

        // SAFETY: We just checked `translations` contains at least 2 entries
        let mut converter = unsafe { Utf8ToUtf16Converter::new(&self.translations, true, None) };
        converter.convert_program(program);
    }

    /// Convert all spans in AST and comments to UTF-16.
    pub fn convert_program_and_comments(&self, program: &mut Program<'_>) {
        if let Some(mut converter) = self.converter() {
            converter.convert_program(program);

            converter.reset();

            for comment in &mut program.comments {
                converter.convert_span(&mut comment.span);
            }
        }
    }

    /// Convert all spans in comments to UTF-16.
    pub fn convert_comments(&self, comments: &mut [Comment]) {
        if let Some(mut converter) = self.converter() {
            for comment in comments {
                converter.convert_span(&mut comment.span);
            }
        }
    }

    /// Convert all spans in `ModuleRecord` to UTF-16.
    pub fn convert_module_record(&self, module_record: &mut ModuleRecord<'_>) {
        if let Some(mut converter) = self.converter() {
            converter.visit_module_record(module_record);
        }
    }

    /// Convert a single UTF-16 offset back to UTF-8.
    pub fn convert_offset_back(&self, utf16_offset: &mut u32) {
        if let Some(converter) = self.converter() {
            converter.convert_offset_back(utf16_offset);
        }
    }

    /// Convert [`Span`] from UTF-16 offsets to UTF-8 offsets.
    pub fn convert_span_back(&self, span: &mut Span) {
        if let Some(converter) = self.converter() {
            converter.convert_span_back(span);
        }
    }
}

/// Get location of source text in memory.
///
/// `offset` is the number of bytes trimmed off the start of the source text
/// (see [`Utf8ToUtf16::new_with_offset`]).
///
/// Returns address of UTF-8 offset 0, and UTF-8 offset of end of source text.
fn source_location(source_text: &str, offset: u32) -> (usize, usize) {
    let source_start_addr = source_text.as_ptr().addr().wrapping_sub(offset as usize);
    let source_end_offset = offset as usize + source_text.len();
    (source_start_addr, source_end_offset)
}

#[cfg(test)]
mod test {
    use oxc_allocator::Allocator;
    use oxc_ast::{ast::*, builder::DummyAstBuilder};
    use oxc_span::{GetSpan, SourceType, Span};
    use oxc_str::JSStr;

    use super::Utf8ToUtf16;

    #[test]
    fn translate_ast() {
        let allocator = Allocator::new();
        let ast = DummyAstBuilder::new(&allocator);

        let mut program = Program::new(
            Span::new(0, 15),
            SourceType::default(),
            ";'🤨' // 🤨",
            [Comment::new(8, 15, CommentKind::Line)],
            None,
            [],
            [
                Statement::new_empty_statement(Span::new(0, 1), &ast),
                Statement::new_expression_statement(
                    Span::new(1, 7),
                    Expression::new_string_literal(Span::new(1, 7), "🤨", None, &ast),
                    &ast,
                ),
            ],
            &ast,
        );

        let span_converter = Utf8ToUtf16::new(program.source_text);
        span_converter.convert_program(&mut program);
        span_converter.convert_comments(&mut program.comments);

        assert_eq!(program.span, Span::new(0, 11));
        assert_eq!(program.body[1].span(), Span::new(1, 5));
        let Statement::ExpressionStatement(expr_stmt) = &program.body[1] else { unreachable!() };
        let Expression::StringLiteral(s) = &expr_stmt.expression else { unreachable!() };
        assert_eq!(s.span, Span::new(1, 5));
        assert_eq!(program.comments[0].span, Span::new(6, 11));

        // Check converting back from UTF-16 to UTF-8
        let convert_back = |utf16_offset: u32| {
            let mut utf8_offset = utf16_offset;
            span_converter.convert_offset_back(&mut utf8_offset);
            utf8_offset
        };

        assert_eq!(convert_back(0), 0);
        assert_eq!(convert_back(2), 2);
        assert_eq!(convert_back(4), 6);
        assert_eq!(convert_back(9), 11);
        assert_eq!(convert_back(11), 15);
    }

    #[test]
    fn translate_offsets() {
        assert_eq!('_'.len_utf8(), 1);
        assert_eq!('_'.len_utf16(), 1);
        assert_eq!('£'.len_utf8(), 2);
        assert_eq!('£'.len_utf16(), 1);
        assert_eq!('ऊ'.len_utf8(), 3);
        assert_eq!('ऊ'.len_utf16(), 1);
        assert_eq!('🤨'.len_utf8(), 4);
        assert_eq!('🤨'.len_utf16(), 2);

        let cases: &[(&str, &[(u32, u32)])] = &[
            // 1-byte
            ("_", &[(0, 0), (1, 1)]),
            // 2-byte
            ("£", &[(0, 0), (2, 1)]),
            ("£_", &[(0, 0), (2, 1), (3, 2)]),
            ("_£", &[(0, 0), (1, 1), (3, 2)]),
            ("_£_", &[(0, 0), (1, 1), (3, 2), (4, 3)]),
            ("_££_", &[(0, 0), (1, 1), (3, 2), (5, 3), (6, 4)]),
            ("_£_£_", &[(0, 0), (1, 1), (3, 2), (4, 3), (6, 4), (7, 5)]),
            // 3-byte
            ("ऊ", &[(0, 0), (3, 1)]),
            ("ऊ_", &[(0, 0), (3, 1), (4, 2)]),
            ("_ऊ", &[(0, 0), (1, 1), (4, 2)]),
            ("_ऊ_", &[(0, 0), (1, 1), (4, 2), (5, 3)]),
            ("_ऊऊ_", &[(0, 0), (1, 1), (4, 2), (7, 3), (8, 4)]),
            ("_ऊ_ऊ_", &[(0, 0), (1, 1), (4, 2), (5, 3), (8, 4), (9, 5)]),
            // 4-byte
            ("🤨", &[(0, 0), (4, 2)]),
            ("🤨_", &[(0, 0), (4, 2), (5, 3)]),
            ("_🤨", &[(0, 0), (1, 1), (5, 3)]),
            ("_🤨_", &[(0, 0), (1, 1), (5, 3), (6, 4)]),
            ("_🤨🤨_", &[(0, 0), (1, 1), (5, 3), (9, 5), (10, 6)]),
            ("_🤨_🤨_", &[(0, 0), (1, 1), (5, 3), (6, 4), (10, 6), (11, 7)]),
        ];

        // Convert cases to `Vec`
        let mut cases_vec = cases
            .iter()
            .map(|&(text, translations)| (text, translations.to_vec()))
            .collect::<Vec<_>>();

        // Create 1 long string containing 99 repeats of each test case, concatenated
        let repeats = 99u32;
        let mut texts = String::new();
        for (text, _) in cases {
            for _i in 0..repeats {
                texts.push_str(text);
            }
        }

        // Generate more test cases for each of the defined cases repeated 99 times.
        // Each case references a slice of the large `texts` string.
        // Reason we do that is so that these string slices have uneven alignments, to exercise all parts
        // of `build_translations`, which handles unaligned header/tail differently from the main body
        // of the source text.
        // The number of repeats is 99, for the same reason - to ensure each string slice begins at
        // a memory address which is not evenly aligned.
        let mut offset = 0;
        for &(text, translations) in cases {
            let end_offset = offset + text.len() * (repeats as usize);
            let repeated_text = &texts[offset..end_offset];

            let (len_utf8, len_utf16) = *translations.last().unwrap();
            assert_eq!(text.len(), len_utf8 as usize);

            let mut repeated_translations = vec![];
            for i in 0..repeats {
                for &(offset_utf8, offset_utf16) in translations {
                    repeated_translations
                        .push((offset_utf8 + len_utf8 * i, offset_utf16 + len_utf16 * i));
                }
            }

            cases_vec.push((repeated_text, repeated_translations));

            offset = end_offset;
        }

        for (text, translations) in cases_vec {
            let table = Utf8ToUtf16::new(text);
            let converter = table.converter();
            if let Some(mut converter) = converter {
                // Iterate in forwards order
                for &(utf8_offset, expected_utf16_offset) in &translations {
                    let mut utf16_offset = utf8_offset;
                    converter.convert_offset(&mut utf16_offset);
                    assert_eq!(utf16_offset, expected_utf16_offset);
                }

                // Iterate in backwards order
                for &(utf8_offset, expected_utf16_offset) in translations.iter().rev() {
                    let mut utf16_offset = utf8_offset;
                    converter.convert_offset(&mut utf16_offset);
                    assert_eq!(utf16_offset, expected_utf16_offset);
                }

                // Convert back from UTF-16 to UTF-8
                for &(expected_utf8_offset, utf16_offset) in &translations {
                    let mut utf8_offset = utf16_offset;
                    converter.convert_offset_back(&mut utf8_offset);
                    assert_eq!(utf8_offset, expected_utf8_offset);
                }
            } else {
                // No Unicode chars. All offsets should be the same.
                for &(utf8_offset, expected_utf16_offset) in &translations {
                    assert_eq!(utf8_offset, expected_utf16_offset);
                }
            }
        }
    }

    #[test]
    fn translate_offsets_after_trimmed_bom() {
        const BOM_LEN: u32 = 3;

        // Source text has the BOM trimmed off the start, but spans are still relative to the file
        // including the BOM, so the offsets in the table are too.
        let table = Utf8ToUtf16::new_with_offset("/*x*/'é'", BOM_LEN);
        let mut converter = table.converter().unwrap();

        // (UTF-8 offset including BOM, UTF-16 offset excluding BOM)
        let offsets = [(3u32, 0u32), (8, 5), (9, 6), (11, 7), (12, 8)];
        for (utf8_offset, expected_utf16_offset) in offsets {
            let mut offset = utf8_offset;
            converter.convert_offset(&mut offset);
            assert_eq!(offset, expected_utf16_offset);
        }

        for (expected_utf8_offset, utf16_offset) in offsets {
            let mut offset = utf16_offset;
            converter.convert_offset_back(&mut offset);
            assert_eq!(offset, expected_utf8_offset);
        }
    }

    #[test]
    fn translate_offsets_with_trimmed_prefix() {
        // Linter trims a BOM, or the leading newline of a Vue/Astro/Svelte fragment, off the source
        // text before building the table. The trimmed prefix contributes no UTF-16 characters, but
        // spans remain relative to the untrimmed source. So an offset in the trimmed source has to
        // convert the same way it would with nothing trimmed.
        //
        // 1 = `\n` after `<script>`, 2 = `\r\n` after `<script>`, 3 = BOM.
        const TRIMMED_LENS: [u32; 3] = [1, 2, 3];

        let sources = [
            // Non-ASCII character at offset 0, and 1 byte in. These produce a table entry whose
            // `utf8_offset` is lower than its `utf16_difference` if the trimmed prefix is not added
            // back on, which makes `convert_offset_slow` underflow - a panic in debug builds, and a
            // `u32::MAX` offset in release builds.
            "£abcd",
            "ऊabcd",
            "🤨abcd",
            "a£bcd",
            "aऊbcd",
            // A comment immediately before a 2-byte character. The comment's end offset and the
            // string's start offset are the same offset, which is why the original bug report saw
            // this on comments.
            "/*x*/'£';",
            // 2-byte, 3-byte and 4-byte characters in one source. An error of up to 3 bytes in the
            // table is invisible if all the non-ASCII characters are 4 bytes wide, because every
            // offset it corrupts then falls inside a character, and so is never the start or end of
            // a span.
            "_£_ऊ_🤨_",
        ];

        // Also test each source repeated, as a slice of one long string. The slices have uneven
        // alignments and are longer than a chunk, so between them they exercise the unaligned head,
        // the aligned body, and the tail of `build_translations`. Same trick as `translate_offsets`,
        // for the same reason.
        let repeats = 9;
        let mut texts = String::new();
        for source_text in sources {
            for _i in 0..repeats {
                texts.push_str(source_text);
            }
        }

        let mut cases = sources.to_vec();
        let mut start_offset = 0;
        for source_text in sources {
            let end_offset = start_offset + source_text.len() * repeats;
            cases.push(&texts[start_offset..end_offset]);
            start_offset = end_offset;
        }

        #[expect(clippy::cast_possible_truncation)]
        for source_text in cases {
            // UTF-16 offset of a UTF-8 offset in `source_text`, calculated independently of
            // `Utf8ToUtf16`. Only defined on character boundaries.
            let expected_utf16_offset =
                |utf8_offset: usize| source_text[..utf8_offset].encode_utf16().count() as u32;
            let boundaries =
                || (0..=source_text.len()).filter(|&offset| source_text.is_char_boundary(offset));

            for trimmed_len in TRIMMED_LENS {
                let table = Utf8ToUtf16::new_with_offset(source_text, trimmed_len);
                let mut converter = table.converter().unwrap();

                // Ascending order - how spans are converted when walking an AST straight from parser
                for utf8_offset in boundaries() {
                    let mut offset = utf8_offset as u32 + trimmed_len;
                    converter.convert_offset(&mut offset);
                    let expected = expected_utf16_offset(utf8_offset);
                    assert_eq!(
                        offset, expected,
                        "{source_text:?} trimmed {trimmed_len} at {utf8_offset}"
                    );
                }

                // Descending order, through the same converter. Takes `find_range_before`, which
                // relies on the table being sorted by `utf8_offset`.
                for utf8_offset in boundaries().rev() {
                    let mut offset = utf8_offset as u32 + trimmed_len;
                    converter.convert_offset(&mut offset);
                    let expected = expected_utf16_offset(utf8_offset);
                    assert_eq!(
                        offset, expected,
                        "{source_text:?} trimmed {trimmed_len} at {utf8_offset} (descending)"
                    );
                }

                // Back from UTF-16 to UTF-8 - the direction diagnostics and fixes from JS plugins
                // are converted in
                let converter = table.converter().unwrap();
                for utf8_offset in boundaries() {
                    let mut offset = expected_utf16_offset(utf8_offset);
                    converter.convert_offset_back(&mut offset);
                    let expected = utf8_offset as u32 + trimmed_len;
                    assert_eq!(
                        offset, expected,
                        "{source_text:?} trimmed {trimmed_len} back to {utf8_offset}"
                    );
                }

                // Offsets which are not on a character boundary have no UTF-16 offset to compare
                // against, but they must still convert exactly as they do with nothing trimmed.
                // Every source contains a non-ASCII character, so `new` always yields a converter.
                let whole_table = Utf8ToUtf16::new(source_text);
                let mut whole = whole_table.converter().unwrap();
                let mut trimmed = table.converter().unwrap();
                for utf8_offset in 0..=(source_text.len() as u32) {
                    let mut expected = utf8_offset;
                    whole.convert_offset(&mut expected);

                    let mut offset = utf8_offset + trimmed_len;
                    trimmed.convert_offset(&mut offset);

                    assert_eq!(
                        offset, expected,
                        "{source_text:?} trimmed {trimmed_len} at {utf8_offset}"
                    );
                }
            }
        }
    }

    #[test]
    fn non_ascii_offsets() {
        let mut text = "_".repeat(100);
        text.push_str("£_ऊ_🤨_");
        text.push_str(&"_".repeat(40));

        // Every slice of `text` which starts and ends on a character boundary.
        // Between them, these slices have the first non-ASCII character at every offset from 0 to 100,
        // and the first and last non-ASCII characters of each width. They start at every alignment,
        // and include slices which are all ASCII.
        // So they exercise the unaligned head, the aligned body, and the tail of `build_translations`.
        let boundaries = || (0..=text.len()).filter(|&offset| text.is_char_boundary(offset));
        for start in boundaries() {
            for end in boundaries().filter(|&end| end >= start) {
                let source_text = &text[start..end];

                #[expect(clippy::cast_possible_truncation)]
                let expected_first = source_text
                    .bytes()
                    .position(|byte| !byte.is_ascii())
                    .unwrap_or(source_text.len()) as u32;
                #[expect(clippy::cast_possible_truncation)]
                let expected_last_end = source_text
                    .bytes()
                    .rposition(|byte| !byte.is_ascii())
                    .map_or(0, |index| index + 1) as u32;

                let expected = (expected_first, expected_last_end);

                let table = Utf8ToUtf16::new(source_text);
                assert_eq!(table.non_ascii_offsets(), expected, "{start}..{end}");

                // Offsets are relative to start of `source_text`, not including the trimmed prefix
                let table = Utf8ToUtf16::new_with_offset(source_text, 3);
                assert_eq!(table.non_ascii_offsets(), expected, "{start}..{end} trimmed 3");
            }
        }
    }

    #[test]
    fn raw_transfer_converter_copies_non_ascii_strs() {
        // Non-ASCII characters of each width, alone and adjacent, with runs of ASCII between them
        let text = "ab£cd_ऊ🤨e£ऊ_fgh🤨__ij£";

        // Check every slice of `text` which starts and ends on a character boundary,
        // with the converter's current range set to the one containing start of the slice,
        // as a visitor's would be. Reach that range by searching both forwards and backwards.
        let boundaries = || (0..=text.len()).filter(|&offset| text.is_char_boundary(offset));

        let allocator = Allocator::default();
        for trimmed_len in [0, 1, 3] {
            let table = if trimmed_len == 0 {
                Utf8ToUtf16::new(text)
            } else {
                Utf8ToUtf16::new_with_offset(text, trimmed_len)
            };
            let mut converter = table.raw_transfer_converter(&allocator).unwrap();

            for start in boundaries() {
                for end in boundaries().filter(|&end| end >= start) {
                    let original = &text[start..end];
                    #[expect(clippy::cast_possible_truncation)]
                    let (start_offset, end_of_text_offset) =
                        (start as u32 + trimmed_len, text.len() as u32 + trimmed_len);

                    for search_backwards in [false, true] {
                        // `convert_offset` doesn't move current range for offset 0,
                        // so cannot search backwards to it
                        if search_backwards && start_offset == 0 {
                            continue;
                        }

                        // Check string is copied if it contains non-ASCII characters, and otherwise
                        // left in place
                        let check = |converted: &[u8]| {
                            assert_eq!(converted, original.as_bytes());
                            let is_copied = converted.as_ptr() != original.as_ptr();
                            assert_eq!(
                                is_copied,
                                !original.is_ascii(),
                                "{start}..{end} trimmed {trimmed_len} backwards {search_backwards}"
                            );
                        };

                        // Set current range to the one containing start of the string
                        converter.reset();
                        if search_backwards {
                            converter.convert_offset(&mut end_of_text_offset.clone());
                        }
                        converter.convert_offset(&mut start_offset.clone());

                        let mut s = Str::from(original);
                        converter.convert_str(&mut s);
                        check(s.as_bytes());

                        // Copy of `Ident` has same hash
                        let mut ident = Ident::from(original);
                        converter.convert_ident(&mut ident);
                        check(ident.as_str().as_bytes());
                        assert_eq!(ident, Ident::from(original));

                        let mut js_str = JSStr::from(original);
                        converter.convert_js_str(&mut js_str);
                        check(js_str.as_bytes());
                        assert!(!js_str.has_lone_surrogate());
                    }
                }
            }
        }

        // Empty string at start of source text is not copied, even when current range doesn't
        // contain it
        let table = Utf8ToUtf16::new(text);
        let mut converter = table.raw_transfer_converter(&allocator).unwrap();
        #[expect(clippy::cast_possible_truncation)]
        let mut offset = text.len() as u32;
        converter.convert_offset(&mut offset);
        let mut s = Str::from(&text[..0]);
        converter.convert_str(&mut s);
        assert_eq!(s.as_ptr(), text.as_ptr());

        // String which is not in source text is not copied
        let converter = table.raw_transfer_converter(&allocator).unwrap();
        let other_text = text.to_string();
        let mut s = Str::from(other_text.as_str());
        converter.convert_str(&mut s);
        assert_eq!(s.as_ptr(), other_text.as_ptr());

        // Converter which is not for raw transfer does not copy strings
        let converter = table.converter().unwrap();
        let mut s = Str::from(text);
        converter.convert_str(&mut s);
        assert_eq!(s.as_ptr(), text.as_ptr());
    }

    // Check assumptions about how many UTF-16 chars result from different UTF-8 character sequences,
    // which are relied on by `build_table`
    #[test]
    fn char_lengths() {
        macro_rules! assert_utf8_bytes_eq {
            ($c:expr, $bytes:expr) => {{
                let mut buffer = [0; 4];
                let bytes = $c.encode_utf8(&mut buffer).as_bytes();
                assert!($bytes == bytes);
            }};
        }

        // All 1-byte UTF-8 character sequences = 1 x UTF-16 character.
        // First byte is 0x00 - 0x7F.
        let min_1_byte_char = char::from_u32(0).unwrap();
        assert_eq!(min_1_byte_char.len_utf8(), 1);
        assert_eq!(min_1_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(min_1_byte_char, [0x00]);
        let max_1_byte_char = char::from_u32(0x7F).unwrap();
        assert_eq!(max_1_byte_char.len_utf8(), 1);
        assert_eq!(max_1_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(max_1_byte_char, [0x7F]);

        // All 2-byte UTF-8 character sequences = 1 x UTF-16 character
        // First byte is 0xC2 - 0xDF.
        let min_2_byte_char = char::from_u32(0x80).unwrap();
        assert_eq!(min_2_byte_char.len_utf8(), 2);
        assert_eq!(min_2_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(min_2_byte_char, [0xC2, 0x80]);
        let max_2_byte_char = char::from_u32(0x7FF).unwrap();
        assert_eq!(max_2_byte_char.len_utf8(), 2);
        assert_eq!(max_2_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(max_2_byte_char, [0xDF, 0xBF]);

        // All 3-byte UTF-8 character sequences = 1 x UTF-16 character
        // First byte is 0xE0 - 0xEF.
        let min_3_byte_char = char::from_u32(0x800).unwrap();
        assert_eq!(min_3_byte_char.len_utf8(), 3);
        assert_eq!(min_3_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(min_3_byte_char, [0xE0, 0xA0, 0x80]);
        let max_3_byte_char = char::from_u32(0xFFFF).unwrap();
        assert_eq!(max_3_byte_char.len_utf8(), 3);
        assert_eq!(max_3_byte_char.len_utf16(), 1);
        assert_utf8_bytes_eq!(max_3_byte_char, [0xEF, 0xBF, 0xBF]);

        // All 4-byte UTF-8 character sequences = 2 x UTF-16 characters
        // First byte is 0xF0 - 0xF4.
        let min_4_byte_char = char::from_u32(0x10000).unwrap();
        assert_eq!(min_4_byte_char.len_utf8(), 4);
        assert_eq!(min_4_byte_char.len_utf16(), 2);
        assert_utf8_bytes_eq!(min_4_byte_char, [0xF0, 0x90, 0x80, 0x80]);
        let max_4_byte_char = char::MAX;
        assert_eq!(max_4_byte_char.len_utf8(), 4);
        assert_eq!(max_4_byte_char.len_utf16(), 2);
        assert_utf8_bytes_eq!(max_4_byte_char, [0xF4, 0x8F, 0xBF, 0xBF]);
    }
}
