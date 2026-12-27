use std::{borrow::Cow, collections::hash_map::Entry, path::Path};

use oxc_index::{IndexVec, define_nonmax_u32_index_type};
use oxc_span::Span;
use oxc_syntax::line_terminator::{LS, LS_LAST_2_BYTES, LS_OR_PS_FIRST_BYTE, PS, PS_LAST_2_BYTES};
use rustc_hash::FxHashMap;

/// Number of lines to check with linear search when translating byte position to line index
const LINE_SEARCH_LINEAR_ITERATIONS: usize = 16;

/// Bytes processed per SWAR (SIMD-within-a-register) word.
const STRIDE: usize = 8;
const LO: u64 = 0x0101_0101_0101_0101;
const HI: u64 = 0x8080_8080_8080_8080;

/// Mark each byte of `word` that is `\n` (0x0A), `\r` (0x0D), or non-ASCII (>= 0x80)
/// by setting the high bit of that byte, using the classic "zero byte in a word" bit trick.
///
/// The result is non-zero if and only if `word` contains such a byte. Borrows only propagate
/// toward more significant bytes, so the least significant set bit always marks a real match,
/// but bytes above a match may also be marked.
#[inline]
fn special_bytes(word: u64) -> u64 {
    let lf = word ^ (LO * u64::from(b'\n'));
    let cr = word ^ (LO * u64::from(b'\r'));
    let has_lf = lf.wrapping_sub(LO) & !lf & HI;
    let has_cr = cr.wrapping_sub(LO) & !cr & HI;
    has_lf | has_cr | (word & HI)
}

define_nonmax_u32_index_type! {
    /// Index into vec of `ColumnOffsets`
    struct ColumnOffsetsId;
}

/// Line offset tables.
///
/// Used for tracking lines and columns from byte offsets via binary search.
///
/// Code is adapted from [esbuild](https://github.com/evanw/esbuild/blob/cc74e6042a9f573bf58e1e3f165ebda70af4ad3b/internal/js_printer/js_printer.go#L4806-L4808)
///
/// Most lines of source code will not contain Unicode chars, so optimize storage for this common case.
///
/// Each line is represented by a `Line`.
/// Where a line is entirely ASCII, translating byte offset to UTF-16 column is simple,
/// given the byte offset of start of line. A column lookup table isn't needed for that line.
/// In this case, `Line::column_offsets_id` is `None`.
/// For rare lines which do contain Unicode chars, we store column offsets in a `ColumnOffsets` which
/// is stored in a separate `IndexVec`. `Line::column_offsets_id` contains index for that line's `ColumnOffsets`.
/// All column lookup tables share one buffer, indexed by `ColumnOffsets::start`.
/// Storing column offset info which is rarely used in a separate structure keeps `Line` as small as possible.
#[derive(Debug, Default)]
pub struct LineOffsetTables {
    lines: Vec<Line>,
    column_offsets: IndexVec<ColumnOffsetsId, ColumnOffsets>,
    columns: Vec<ColumnBlock>,
}

#[derive(Debug)]
pub struct Line {
    byte_offset_to_start_of_line: u32,
    column_offsets_id: Option<ColumnOffsetsId>,
}

#[derive(Debug)]
pub struct ColumnOffsets {
    byte_offset_to_first: u32,
    start: u32,
}

/// UTF-16 columns for 16 consecutive byte positions, starting at the first
/// non-ASCII byte on a line. Each position has two bits. Set one bit per
/// UTF-16 code unit at the position *after* each character, so positions
/// inside a multibyte character still resolve to its starting column.
#[derive(Debug)]
struct ColumnBlock {
    base: u32,
    increments: u32,
}

impl ColumnBlock {
    const LEN: usize = 16;

    fn column(&self, offset: usize) -> u32 {
        let shift = 2 * (Self::LEN - 1 - offset % Self::LEN);
        self.base + (self.increments << shift).count_ones()
    }
}

pub struct SourcemapBuilder<'a> {
    source_name: String,
    original_source: &'a str,
    names: Vec<&'a str>,
    names_map: FxHashMap<&'a str, u32>,
    tokens: Vec<oxc_sourcemap::Token>,
    last_generated_update: usize,
    last_position: Option<u32>,
    last_token_has_name: bool,
    line_offset_tables: LineOffsetTables,
    generated_line: u32,
    generated_column: u32,
    /// Tracks the last accessed line index to optimize sequential lookups in `search_original_line_and_column`.
    /// Most calls to this method access positions in increasing order (e.g., when mapping source tokens linearly),
    /// so we can avoid unnecessary binary searches by advancing linearly from this cached index.
    last_line_lookup: u32,
    // Positions in this interval are on the cached line and have ASCII columns.
    last_line_start: u32,
    last_line_ascii_len: u32,
}

impl<'a> SourcemapBuilder<'a> {
    pub fn new(path: &Path, source_text: &'a str) -> Self {
        let line_offset_tables = Self::generate_line_offset_tables(source_text);
        // Estimate mapping and name counts from source length to reduce reallocations.
        let source_len = source_text.len();
        Self {
            source_name: path.to_string_lossy().into_owned(),
            original_source: source_text,
            names: Vec::with_capacity(source_len / 64),
            names_map: FxHashMap::default(),
            // Most code has 8 or more source bytes per mapping. Denser code, like minified input,
            // grows the `Vec`.
            tokens: Vec::with_capacity(source_len / 8),
            last_generated_update: 0,
            last_position: None,
            last_token_has_name: false,
            line_offset_tables,
            generated_line: 0,
            generated_column: 0,
            last_line_lookup: 0,
            last_line_start: 0,
            last_line_ascii_len: 0,
        }
    }

    /// Account for the output printed after the last mapping, so the generated lines there are
    /// covered too (see [`Self::cover_line`]). Call once printing is complete.
    pub fn finalize(&mut self, output: &[u8]) {
        self.update_generated_line_and_column(output);
    }

    pub fn into_sourcemap(self) -> oxc_sourcemap::SourceMap<'a> {
        oxc_sourcemap::SourceMap::from_parts(oxc_sourcemap::SourceMapParts {
            file: None,
            names: self.names.into_iter().map(Cow::Borrowed).collect(),
            source_root: None,
            sources: vec![Some(Cow::Owned(self.source_name))],
            source_contents: vec![Some(Cow::Borrowed(self.original_source))],
            tokens: self.tokens.into_boxed_slice(),
            token_chunks: None,
            ignore_list: None,
            debug_id: None,
            scopes: None,
            ranges: None,
        })
    }

    #[inline(never)]
    pub fn add_postfix_mapping(&mut self, output: &[u8], span: Span) {
        let end = span.end as usize;
        if span.is_empty() || end >= self.original_source.len() {
            return;
        }
        let byte = self.original_source.as_bytes()[end];
        let position = if byte <= b' ' || byte == b'/' || !byte.is_ascii() {
            self.postfix_after_trivia(end).unwrap_or(span.end)
        } else {
            span.end
        };
        self.add_source_mapping(output, position, None);
    }

    // Comments may have been stripped. Only advance if the next token is chain punctuation,
    // since transformed operands can carry unrelated source spans.
    fn postfix_after_trivia(&self, end: usize) -> Option<u32> {
        use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};
        let mut rest = self.original_source.get(end..)?;
        loop {
            rest = rest.trim_ascii_start();
            match *rest.as_bytes().first()? {
                b'(' | b'[' | b'.' | b'`' => break,
                b'?' if rest.starts_with("?.") => break,
                b'/' => rest = self.skip_postfix_comment(rest)?,
                0x0B | 0x80..=0xFF => {
                    let c = rest.chars().next()?;
                    if !is_white_space(c) && !is_line_terminator(c) {
                        return None;
                    }
                    rest = &rest[c.len_utf8()..];
                }
                _ => return None,
            }
        }
        u32::try_from(self.original_source.len() - rest.len()).ok()
    }

    #[inline(never)]
    fn skip_postfix_comment(&self, rest: &'a str) -> Option<&'a str> {
        if rest.starts_with("//") {
            // Reuse the line table, including CRLF and Unicode line terminators.
            let offset = u32::try_from(self.original_source.len() - rest.len()).ok()?;
            let line = self.search_original_line(offset);
            let next = self.line_offset_tables.lines.get(line + 1)?;
            Some(&self.original_source[next.byte_offset_to_start_of_line as usize..])
        } else {
            let comment = rest.strip_prefix("/*")?;
            let end = comment.as_bytes().windows(2).position(|pair| pair == b"*/")?;
            Some(&comment[end + 2..])
        }
    }

    pub fn add_source_mapping_for_name(&mut self, output: &[u8], span: Span, name: &str) {
        // Unchanged identifiers usually borrow their spelling from the source.
        let token_name = self
            .original_name(span, name)
            .filter(|&original| !std::ptr::eq(original, name) && original != name);
        self.add_source_mapping(output, span.start, token_name);
    }

    /// Add a mapping for a private identifier, which prints as `#` followed by `name`.
    ///
    /// The token is `#name`, so that is what the mapping is compared against and what it records.
    pub fn add_source_mapping_for_private_name(&mut self, output: &[u8], span: Span, name: &str) {
        let original_name = self.original_name(span, name);
        let unchanged = original_name.is_some_and(|original| {
            original
                .as_bytes()
                .split_first()
                .is_some_and(|(&hash, rest)| hash == b'#' && rest == name.as_bytes())
        });
        let token_name = if unchanged { None } else { original_name };
        self.add_source_mapping(output, span.start, token_name);
    }

    /// Get the source text `span` covers, which is the name to record unless nothing was renamed.
    fn original_name(&self, span: Span, name: &str) -> Option<&'a str> {
        debug_assert!(
            (span.end as usize) <= self.original_source.len(),
            "violated {}:{} <= {} for {name}",
            span.start,
            span.end,
            self.original_source.len()
        );
        self.original_source.get(span.start as usize..span.end as usize)
    }

    /// End the preceding source range before emitting generated code.
    pub fn add_unmapped_source_mapping(&mut self, output: &[u8]) {
        if self.last_position.is_none() {
            return;
        }
        self.update_generated_line_and_column(output);
        let token =
            oxc_sourcemap::Token::new(self.generated_line, self.generated_column, 0, 0, None, None);
        match self.tokens.last_mut() {
            Some(last)
                if last.get_dst_line() == self.generated_line
                    && last.get_dst_col() == self.generated_column =>
            {
                *last = token;
            }
            _ => self.tokens.push(token),
        }
        self.last_position = None;
        self.last_token_has_name = false;
    }

    pub fn add_source_mapping(&mut self, output: &[u8], position: u32, name: Option<&'a str>) {
        if self.last_position == Some(position) {
            if let Some(name) = name
                && !self.last_token_has_name
            {
                let name_id = self.add_name(name);
                let token = self.tokens.last_mut().unwrap();
                *token = oxc_sourcemap::Token::new(
                    token.get_dst_line(),
                    token.get_dst_col(),
                    token.get_src_line(),
                    token.get_src_col(),
                    token.get_source_id(),
                    Some(name_id),
                );
                self.last_token_has_name = true;
            }
            return;
        }
        let (original_line, original_column) = self.search_original_line_and_column(position);
        self.update_generated_line_and_column(output);
        let name_id = name.map(|s| self.add_name(s));
        let token = oxc_sourcemap::Token::new(
            self.generated_line,
            self.generated_column,
            original_line,
            original_column,
            Some(0),
            name_id,
        );
        // Nothing was printed since the last mapping, so the last mapping is for an outer node
        // (for example a class member that starts at a removed `public` modifier, or a removed `(`).
        // Source map consumers use the first mapping at a generated position,
        // so replace it with this mapping, which is for the token that is printed here.
        match self.tokens.last_mut() {
            Some(last)
                if last.get_dst_line() == self.generated_line
                    && last.get_dst_col() == self.generated_column =>
            {
                *last = token;
            }
            _ => self.tokens.push(token),
        }
        self.last_position = Some(position);
        self.last_token_has_name = name_id.is_some();
    }

    fn add_name(&mut self, name: &'a str) -> u32 {
        match self.names_map.entry(name) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let id = u32::try_from(self.names.len())
                    .expect("sourcemap names length should fit in u32");
                entry.insert(id);
                self.names.push(name);
                id
            }
        }
    }

    #[expect(clippy::cast_possible_truncation)]
    fn search_original_line_and_column(&mut self, position: u32) -> (u32, u32) {
        // Positions before the cached line wrap past its length.
        let column = position.wrapping_sub(self.last_line_start);
        if column < self.last_line_ascii_len {
            return (self.last_line_lookup, column);
        }
        let original_line = self.search_original_line(position);

        // Store line index as starting point for next search
        self.last_line_lookup = original_line as u32;

        let line = &self.line_offset_tables.lines[original_line];
        self.last_line_start = line.byte_offset_to_start_of_line;
        self.last_line_ascii_len = if line.column_offsets_id.is_some() {
            0
        } else {
            self.line_offset_tables
                .lines
                .get(original_line + 1)
                .map_or(u32::MAX, |next| next.byte_offset_to_start_of_line)
                - self.last_line_start
        };
        let mut original_column = position - self.last_line_start;
        if let Some(column_offsets_id) = line.column_offsets_id {
            let column_offsets = &self.line_offset_tables.column_offsets[column_offsets_id];
            if original_column >= column_offsets.byte_offset_to_first {
                let offset = (original_column - column_offsets.byte_offset_to_first) as usize;
                let block = column_offsets.start as usize + offset / ColumnBlock::LEN;
                original_column = self.line_offset_tables.columns[block].column(offset);
            }
        }
        (original_line as u32, original_column)
    }

    /// Find line index for byte index `position`, using line offset table.
    ///
    /// Usually output code is roughly in same order as it was in original source,
    /// so line will be close to the line found in last call to this function.
    ///
    /// So do fast linear search first over a few lines, and fallback to slower binary search
    /// if this doesn't find the line.
    fn search_original_line(&self, position: u32) -> usize {
        let lines = &self.line_offset_tables.lines;
        let idx = self.last_line_lookup as usize;

        if position >= lines[idx].byte_offset_to_start_of_line {
            self.search_original_line_forwards(position)
        } else {
            self.search_original_line_backwards(position)
        }
    }

    /// Find line index for byte index `position`, starting search at `last_line_lookup`,
    /// and working forwards.
    ///
    /// Search forwards, looking for first line which starts *after* `position`.
    /// `position` then must be on the line before that one.
    fn search_original_line_forwards(&self, position: u32) -> usize {
        let lines = &self.line_offset_tables.lines;
        let last_idx = self.last_line_lookup as usize;

        let start_idx = last_idx + 1;
        let end_idx = start_idx + LINE_SEARCH_LINEAR_ITERATIONS;

        // We have a fast path for when there are more than `LINE_SEARCH_LINEAR_ITERATIONS` lines
        // to search (common case unless file is very short).
        // Fast path is do linear search on first `LINE_SEARCH_LINEAR_ITERATIONS` lines,
        // then fallback to binary search over remaining lines.
        // If less than `LINE_SEARCH_LINEAR_ITERATIONS` lines to search, just do linear search,
        // but that's slower as number of lines being searched is not constant, so loop cannot be unrolled.
        if end_idx > lines.len() {
            // Less than `LINE_SEARCH_LINEAR_ITERATIONS` lines to search. Take slow path.
            // Unless file is very short, this branch is rarely taken.
            return self.search_original_line_forwards_when_few_lines(position);
        }

        // Linear search for `LINE_SEARCH_LINEAR_ITERATIONS` lines.
        // Compiler should unroll this loop as it has constant number of iterations.
        // https://godbolt.org/z/heh1cnYa4
        for (line_idx, line) in lines[start_idx..end_idx].iter().enumerate() {
            if line.byte_offset_to_start_of_line > position {
                // This line starts after `position`. `position` must be on previous line.
                return start_idx + line_idx - 1;
            }
        }

        // Line not found yet. Binary search over remaining lines.
        lines[end_idx..].partition_point(|line| line.byte_offset_to_start_of_line <= position)
            + end_idx
            - 1
    }

    #[cold]
    fn search_original_line_forwards_when_few_lines(&self, position: u32) -> usize {
        let lines = &self.line_offset_tables.lines;
        let last_idx = self.last_line_lookup as usize;
        let start_idx = last_idx + 1;

        for (line_idx, line) in lines[start_idx..].iter().enumerate() {
            if line.byte_offset_to_start_of_line > position {
                // This line starts after `position`. `position` must be on previous line.
                return start_idx + line_idx - 1;
            }
        }

        // No line starts after `position`. `position` must be on last line.
        lines.len() - 1
    }

    #[cold]
    fn search_original_line_backwards(&self, position: u32) -> usize {
        let lines = &self.line_offset_tables.lines;
        let end = self.last_line_lookup as usize;
        let start = end.saturating_sub(LINE_SEARCH_LINEAR_ITERATIONS);

        if let Some(idx) =
            lines[start..end].iter().rposition(|line| line.byte_offset_to_start_of_line <= position)
        {
            return start + idx;
        }

        // Line zero starts at byte zero, so the remaining prefix contains a match.
        lines[..start].partition_point(|line| line.byte_offset_to_start_of_line <= position) - 1
    }

    /// Cover the current generated line, which is being left without a token: add one at its
    /// column 0 which repeats the original position of the last token.
    ///
    /// Without this, a generated line which no mapping reaches (the continuation lines of a
    /// multi-line template literal, or the debug object printed for a dev-mode `jsxDEV` call)
    /// has no segment, and source map consumers resolve none of its positions. Istanbul, for
    /// example, drops coverage entries which start or end on such a line.
    /// esbuild covers these lines the same way (`coverLinesWithoutMappings`).
    ///
    /// Nothing is added before the first token, or after an unmapped token, which marks output
    /// the printer deliberately left without a mapping.
    #[cold]
    #[inline(never)]
    fn cover_line(&mut self) {
        if let Some(&last) = self.tokens.last()
            && let Some(source_id) = last.get_source_id()
        {
            self.tokens.push(oxc_sourcemap::Token::new(
                self.generated_line,
                0,
                last.get_src_line(),
                last.get_src_col(),
                Some(source_id),
                None,
            ));
        }
    }

    /// Scan the output printed since the last call, advancing the generated line and column,
    /// and cover the lines left without a token (see [`Self::cover_line`]).
    ///
    /// Callers other than [`Self::finalize`] must add a token on the line this ends on, so the
    /// next scan starts on the line of the last token.
    #[expect(clippy::cast_possible_truncation)]
    fn update_generated_line_and_column(&mut self, output: &[u8]) {
        let len = output.len();
        let start_index = self.last_generated_update;
        debug_assert!(
            self.tokens.last().is_none_or(|token| token.get_dst_line() == self.generated_line),
            "the line a scan starts on should have the last token"
        );

        // Short runs between mappings often contain only ASCII. Read the last
        // word and discard bytes already accounted for by the previous mapping.
        let delta = len - start_index;
        if delta == 0 {
            return;
        }
        if delta <= STRIDE
            && let Some(bytes) = output.last_chunk::<STRIDE>()
            && special_bytes(u64::from_le_bytes(*bytes) >> (8 * (STRIDE - delta))) == 0
        {
            self.generated_column += delta as u32;
            self.last_generated_update = len;
            return;
        }

        // Find last line break
        let mut line_start_index = start_index;
        let mut idx = start_index;
        let mut excess_bytes = 0;

        while idx < len {
            if output[idx].is_ascii() {
                idx += Self::find_ascii_line_end(&output[idx..]);
                if idx >= len {
                    break;
                }
            }

            let byte = output[idx];
            match byte {
                b'\n' => {}
                b'\r' => {
                    // Handle Windows-specific "\r\n" newlines
                    if output.get(idx + 1) == Some(&b'\n') {
                        idx += 1;
                    }
                }
                _ => {
                    if byte == LS_OR_PS_FIRST_BYTE
                        && let Some(next) = output.get(idx + 1..idx + 3)
                        && (next == LS_LAST_2_BYTES || next == PS_LAST_2_BYTES)
                    {
                        idx += 2;
                    } else {
                        // UTF-8 lead bytes encode the width in their leading ones.
                        // Only four-byte characters need two UTF-16 code units.
                        let width = byte.leading_ones() as usize;
                        excess_bytes += width - 1 - usize::from(width == 4);
                        idx += width;
                        continue;
                    }
                }
            }

            // Line break found.
            // Every call except the one in `finalize` is followed by adding a token on the line
            // it ends on, so the line it starts on has the last token. A line left after an
            // earlier line break in this call has no token.
            if line_start_index != start_index {
                self.cover_line();
            }
            line_start_index = idx + 1;
            self.generated_line += 1;
            self.generated_column = 0;
            excess_bytes = 0;
            idx += 1;
        }

        self.generated_column += (len - line_start_index - excess_bytes) as u32;
        self.last_generated_update = len;
    }

    /// Find the first CR, LF, or non-ASCII byte, or return the input length.
    fn find_ascii_line_end(bytes: &[u8]) -> usize {
        let mut offset = 0;
        while offset + STRIDE <= bytes.len() {
            // Load in little-endian order so the first byte in memory is the least significant,
            // and `trailing_zeros` finds the first matching byte on any host.
            let word = u64::from_le_bytes(bytes[offset..offset + STRIDE].try_into().unwrap());
            let special = special_bytes(word);
            if special != 0 {
                return offset + special.trailing_zeros() as usize / 8;
            }
            offset += STRIDE;
        }

        // Fewer than STRIDE bytes remain.
        while offset < bytes.len() {
            let byte = bytes[offset];
            if byte == b'\n' || byte == b'\r' || !byte.is_ascii() {
                break;
            }
            offset += 1;
        }
        offset
    }

    fn generate_line_offset_tables(content: &str) -> LineOffsetTables {
        let mut lines = Vec::with_capacity(content.len() / 24 + 1);
        let mut column_offsets = IndexVec::new();
        // Append all Unicode lines' column tables directly to a shared buffer.
        let mut columns = Vec::new();

        // Process content line-by-line.
        // For each line, start by assuming line will be entirely ASCII, and scan in words.
        // If line is all ASCII, UTF-8 columns and UTF-16 columns are the same,
        // so no column table is needed. This is the fast path for common case.
        // If a Unicode character found, read rest of line char-by-char, populating `columns` Vec.
        // At end of line, go back to top of outer loop, and again assume ASCII for next line.
        let mut line_byte_offset = 0;
        'lines: loop {
            lines.push(Line {
                byte_offset_to_start_of_line: line_byte_offset,
                column_offsets_id: None,
            });

            let remaining = &content.as_bytes()[line_byte_offset as usize..];

            let ascii_end = Self::find_ascii_line_end(remaining);
            let Some(&byte) = remaining.get(ascii_end) else {
                // EOF reached, and remainder of file is plain ASCII.
                break;
            };

            // ASCII line: UTF-8 and UTF-16 columns are identical, so no column table is needed.
            if byte.is_ascii() {
                #[expect(clippy::cast_possible_truncation)]
                let mut byte_offset_from_line_start = ascii_end as u32 + 1;
                // Handle Windows-specific "\r\n" newlines, including across word boundaries.
                if byte == b'\r'
                    && remaining.get(byte_offset_from_line_start as usize) == Some(&b'\n')
                {
                    byte_offset_from_line_start += 1;
                }

                // Line break found.
                // `byte_offset_from_line_start` is now the length of line *including* line break.
                line_byte_offset += byte_offset_from_line_start;
                continue 'lines;
            }

            // Slow path: process the rest of the line char-by-char, starting at the first
            // non-ASCII byte (which may itself start a Unicode line break such as LS/PS).
            #[expect(clippy::cast_possible_truncation)]
            let byte_offset_from_line_start = ascii_end as u32;

            // Record where this line's column table starts in the shared buffer.
            // Each byte before this line adds at most one entry, so `start <= content.len()` fits in `u32`.
            #[expect(clippy::cast_possible_truncation)]
            let start = columns.len() as u32;
            let line = lines.last_mut().unwrap();
            line.column_offsets_id =
                Some(column_offsets.push(ColumnOffsets {
                    byte_offset_to_first: byte_offset_from_line_start,
                    start,
                }));

            let mut block = ColumnBlock { base: byte_offset_from_line_start, increments: 0 };
            line_byte_offset += byte_offset_from_line_start;
            let remaining = &content[line_byte_offset as usize..];
            for (offset, ch) in remaining.char_indices() {
                let end = offset + ch.len_utf8();
                if end / ColumnBlock::LEN != offset / ColumnBlock::LEN {
                    let base = block.base + block.increments.count_ones();
                    columns.push(block);
                    block = ColumnBlock { base, increments: 0 };
                }
                let bits = if ch.len_utf16() == 2 { 3 } else { 1 };
                block.increments |= bits << (2 * (end % ColumnBlock::LEN));

                if matches!(ch, '\r' | '\n' | LS | PS) {
                    columns.push(block);
                    #[expect(clippy::cast_possible_truncation)]
                    let byte_len = end as u32;
                    line_byte_offset += byte_len;
                    if ch == '\r' && remaining.as_bytes().get(end) == Some(&b'\n') {
                        line_byte_offset += 1;
                    }
                    continue 'lines;
                }
            }

            columns.push(block);
            break 'lines;
        }

        LineOffsetTables { lines, column_offsets, columns }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn builder_ascii() {
        assert_mapping("", &[(0, 0, 0)]);
        assert_mapping("a", &[(0, 0, 0), (1, 0, 1)]);
        assert_mapping("\n", &[(0, 0, 0), (1, 1, 0)]);
        assert_mapping("a\n", &[(0, 0, 0), (1, 0, 1), (2, 1, 0)]);
        assert_mapping("\na", &[(0, 0, 0), (1, 1, 0), (2, 1, 1)]);
        assert_mapping(
            "ab\ncd\n\nef",
            &[
                (0, 0, 0),
                (1, 0, 1),
                (2, 0, 2),
                (3, 1, 0),
                (4, 1, 1),
                (5, 1, 2),
                (6, 2, 0),
                (7, 3, 0),
                (8, 3, 1),
                (9, 3, 2),
            ],
        );

        assert_mapping("\r", &[(0, 0, 0), (1, 1, 0)]);
        assert_mapping("\r\r", &[(0, 0, 0), (1, 1, 0), (2, 2, 0)]);
        assert_mapping("a\ra", &[(0, 0, 0), (1, 0, 1), (2, 1, 0), (3, 1, 1)]);

        assert_mapping("\r\n", &[(0, 0, 0), (1, 0, 1), (2, 1, 0)]);
        assert_mapping("\r\n\r\n", &[(0, 0, 0), (1, 0, 1), (2, 1, 0), (3, 1, 1), (4, 2, 0)]);
        assert_mapping("a\r\na", &[(0, 0, 0), (1, 0, 1), (2, 0, 2), (3, 1, 0), (4, 1, 1)]);
    }

    #[test]
    fn builder_ascii_line_break_boundaries() {
        // Lengths either side of SWAR word boundaries, plus one spanning many words.
        for prefix_len in [0_u32, 7, 8, 15, 16, 1023] {
            for terminator in ["\n", "\r", "\r\n"] {
                let source = format!("{}{terminator}x", "a".repeat(prefix_len as usize));
                let next_line = prefix_len + u32::try_from(terminator.len()).unwrap();
                assert_mapping(
                    &source,
                    &[(prefix_len, 0, prefix_len), (next_line, 1, 0), (next_line + 1, 1, 1)],
                );
                assert!(
                    SourcemapBuilder::generate_line_offset_tables(&source)
                        .column_offsets
                        .is_empty()
                );
            }
        }
    }

    #[test]
    fn builder_unicode() {
        assert_mapping("Ö", &[(0, 0, 0), (2, 0, 1)]);
        assert_mapping("ÖÖ", &[(0, 0, 0), (2, 0, 1), (4, 0, 2)]);
        assert_mapping("Ö\n", &[(0, 0, 0), (2, 0, 1), (3, 1, 0)]);
        assert_mapping("ÖÖ\n", &[(0, 0, 0), (2, 0, 1), (4, 0, 2), (5, 1, 0)]);
        assert_mapping("\nÖ", &[(0, 0, 0), (1, 1, 0), (3, 1, 1)]);
        assert_mapping("\nÖÖ", &[(0, 0, 0), (1, 1, 0), (3, 1, 1), (5, 1, 2)]);
        assert_mapping("Ö\nÖ", &[(0, 0, 0), (2, 0, 1), (3, 1, 0), (5, 1, 1)]);
        assert_mapping("\nÖÖ\n", &[(0, 0, 0), (1, 1, 0), (3, 1, 1), (5, 1, 2), (6, 2, 0)]);
        assert_mapping("Ö\ra", &[(0, 0, 0), (2, 0, 1), (3, 1, 0), (4, 1, 1)]);
        assert_mapping("Ö\r\na", &[(0, 0, 0), (2, 0, 1), (3, 0, 2), (4, 1, 0), (5, 1, 1)]);
    }

    #[test]
    fn builder_mixed_unicode_line_terminators() {
        assert_mapping(
            "a\u{2028}😀\r\né\u{2029}中\rb\n",
            &[
                (0, 0, 0),
                (1, 0, 1),
                (4, 1, 0),
                (8, 1, 2),
                (9, 1, 3),
                (10, 2, 0),
                (12, 2, 1),
                (15, 3, 0),
                (18, 3, 1),
                (19, 4, 0),
                (20, 4, 1),
                (21, 5, 0),
            ],
        );
    }

    #[test]
    fn ascii_scan_stops_at_unicode() {
        // Lengths either side of SWAR word boundaries, plus one spanning many words.
        for prefix_len in [0, 7, 8, 15, 16, 1023] {
            let prefix = "x".repeat(prefix_len);
            assert_eq!(SourcemapBuilder::find_ascii_line_end(prefix.as_bytes()), prefix_len);
            for terminator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}", "Ö", "𝄞"] {
                // A distant CR/LF must not make the scan skip over a Unicode separator.
                let source = format!("{prefix}{terminator}{}\n", "x".repeat(4096));
                assert_eq!(SourcemapBuilder::find_ascii_line_end(source.as_bytes()), prefix_len);
            }
        }
    }

    #[test]
    fn ascii_scan_word_and_tail_bytes() {
        // Exercise each byte value at every position in both full words and short tails.
        for len in 1..=24 {
            for index in 0..len {
                for byte in 0..=u8::MAX {
                    let mut bytes = vec![b'x'; len];
                    bytes[index] = byte;
                    let expected =
                        if matches!(byte, b'\n' | b'\r' | 0x80..=0xff) { index } else { len };
                    assert_eq!(SourcemapBuilder::find_ascii_line_end(&bytes), expected);
                }
            }
        }

        // Subtraction can mark bytes after a match too; the first match must be used.
        for bytes in [b"xx\n\x0b\r\x0cxx", b"xx\r\x0c\n\x0bxx", b"xx\x80\n\x0bxxx"] {
            assert_eq!(SourcemapBuilder::find_ascii_line_end(bytes), 2);
        }
    }

    #[test]
    fn builder_unicode_columns_at_word_boundaries() {
        for prefix_len in 0..=16 {
            for unicode in [
                "é",
                "中",
                "😀",
                "😀0123456789中é😀0123456789😀",
                "é0123456789abc",
                "é0123456789ab",
                "é0123456789ab😀",
            ] {
                for terminator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
                    // Alternate ASCII and Unicode lines, then finish with a Unicode EOF
                    // entry. Different prefixes exercise every word alignment.
                    let unicode_line = format!("{}{unicode}x", "a".repeat(prefix_len));
                    let source = format!(
                        "{}{unicode_line}",
                        format!("{unicode_line}{terminator}ascii\n").repeat(20)
                    );
                    let mut builder = SourcemapBuilder::new(Path::new("x.js"), &source);
                    let mut expected = Vec::new();
                    let (mut line, mut column) = (0, 0);
                    let mut chars = source.chars().peekable();
                    while let Some(ch) = chars.next() {
                        expected.extend(std::iter::repeat_n((line, column), ch.len_utf8()));
                        match ch {
                            '\r' => {
                                if chars.peek() == Some(&'\n') {
                                    chars.next();
                                    expected.push((line, column + 1));
                                }
                                line += 1;
                                column = 0;
                            }
                            '\n' | LS | PS => {
                                line += 1;
                                column = 0;
                            }
                            _ => column += u32::try_from(ch.len_utf16()).unwrap(),
                        }
                    }
                    expected.push((line, column));

                    // Include positions inside multibyte chars and CRLF, and reverse
                    // the lookups to exercise the cached line search in both directions.
                    for (position, expected) in
                        expected.iter().enumerate().chain(expected.iter().enumerate().rev())
                    {
                        assert_eq!(
                            builder
                                .search_original_line_and_column(u32::try_from(position).unwrap()),
                            *expected,
                            "prefix {prefix_len}, Unicode {unicode:?}, terminator {terminator:?}, position {position}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn builder_many_unicode_line_separators() {
        // Without bounding the ASCII scan, each LS/PS rescans the remaining suffix: O(n²).
        const LINE_COUNT: usize = 256_000;
        for separator in [LS, PS] {
            let source = format!("x;{separator}").repeat(LINE_COUNT);
            let tables = SourcemapBuilder::generate_line_offset_tables(&source);
            assert_eq!(tables.lines.len(), LINE_COUNT + 1);
            assert_eq!(tables.column_offsets.len(), LINE_COUNT);
            assert_eq!(tables.columns.len(), LINE_COUNT);
            for (index, line) in tables.lines.iter().enumerate() {
                assert_eq!(line.byte_offset_to_start_of_line as usize, index * 5);
                if index == LINE_COUNT {
                    assert!(line.column_offsets_id.is_none());
                } else {
                    let offsets = &tables.column_offsets[line.column_offsets_id.unwrap()];
                    assert_eq!(offsets.byte_offset_to_first, 2);
                    let start = offsets.start as usize;
                    assert_eq!(start, index);
                    assert_eq!(tables.columns[start].base, 2);
                }
            }
        }
    }

    #[test]
    fn builder_with_unordered_position() {
        assert_mapping("\na\nb", &[(4, 2, 1), (0, 0, 0), (1, 1, 0), (2, 1, 1), (3, 2, 0)]);
    }

    fn assert_mapping(source: &str, mappings: &[(u32, u32, u32)]) {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), source);
        for (position, expected_line, expected_col) in mappings.iter().copied() {
            let (line, col) = builder.search_original_line_and_column(position);
            assert_eq!(
                builder.search_original_line_and_column(position),
                (expected_line, expected_col),
                "Incorrect mapping for '{source}' - position {position} = line {line}, column {col}"
            );
        }
    }

    #[test]
    fn add_source_mapping() {
        fn create_mappings(source: &str, line: u32, column: u32) {
            let mut builder = SourcemapBuilder::new(Path::new("x.js"), source);
            let output: Vec<u8> = source.as_bytes().into();
            for (i, _ch) in source.char_indices() {
                #[expect(clippy::cast_possible_truncation)]
                builder.add_source_mapping(&output, i as u32, None);
                assert!(
                    builder.generated_line == line && builder.generated_column == column,
                    "Incorrect generated mapping for '{source}' ({:?}) starting at {i} - line {}, column {}",
                    source.as_bytes(),
                    builder.generated_line,
                    builder.generated_column
                );
                assert_eq!(builder.last_generated_update, source.len());
            }
        }

        create_mappings("", 0, 0);
        create_mappings("abc", 0, 3);
        create_mappings("\n", 1, 0);
        create_mappings("\n\n\n", 3, 0);
        create_mappings("\r", 1, 0);
        create_mappings("\r\r\r", 3, 0);
        create_mappings("\r\n", 1, 0);
        create_mappings("\r\n\r\n\r\n", 3, 0);
        create_mappings("\nabc", 1, 3);
        create_mappings("abc\n", 1, 0);
        create_mappings("\rabc", 1, 3);
        create_mappings("abc\r", 1, 0);
        create_mappings("\r\nabc", 1, 3);
        create_mappings("abc\r\n", 1, 0);
        create_mappings("ÖÖ\nÖ\nÖÖÖ", 2, 3);
        create_mappings("😀é中€\r\n😄€é中x", 1, 6);
        create_mappings("😀é中€\u{2028}😀😀\u{2029}é€😄", 2, 4);
        create_mappings("\u{2028}", 1, 0);
        create_mappings("\u{2029}", 1, 0);
        create_mappings("a\u{2028}b", 1, 1);
        create_mappings("a\u{2029}b", 1, 1);
        create_mappings("`\u{2028}`", 1, 1);
        create_mappings("`\u{2029}`", 1, 1);

        // Long lines (>= 8 bytes) to exercise the SWAR boring-byte fast-forward in
        // `update_generated_line_and_column`, with line breaks / unicode at various offsets.
        create_mappings("abcdefghijklmnop", 0, 16);
        create_mappings("abcdefgh\nijklmnop", 1, 8);
        create_mappings("abcdefghijklmnop\n", 1, 0);
        create_mappings("\nabcdefghijklmnop", 1, 16);
        create_mappings("aaaaaaaaaa\r\nbbbbbbbbbb", 1, 10);
        create_mappings("aaaaaaaaaa\rbbbbbbbbbb", 1, 10);
        create_mappings("aaaaaaaaÖbbbbbbbb", 0, 17);
        create_mappings("aaaaaaaaaaaaaaaa\u{2028}bbbbbbbbbbbbbbbb", 1, 16);
        create_mappings("abcdefghijklmnopqrstuvwxyz0123456789", 0, 36);
        // Line breaks straddling the 8-byte SWAR word boundary (`\r` at index 7).
        create_mappings("aaaaaaa\r\nbbbbbbbb", 1, 8);
        create_mappings("aaaaaaa\rbbbbbbbb", 1, 8);
    }

    #[test]
    fn generated_line_and_column_ascii_tails() {
        for prefix_len in 0..=24 {
            for (suffix, expected_line, expected_column) in [
                ("", 0, prefix_len),
                ("1234567\n", 1, 0),
                ("12345678", 0, prefix_len + 8),
                ("\txyz", 0, prefix_len + 4),
                ("é😀", 0, prefix_len + 3),
                ("\nxyz", 1, 3),
                ("\rxyz", 1, 3),
                ("\r\nxyz", 1, 3),
                ("\u{2028}xyz", 1, 3),
                ("\u{2029}xyz", 1, 3),
            ] {
                let output = format!("{}{suffix}", "a".repeat(prefix_len as usize));
                // Scan the whole output and then just the suffix after an earlier mapping.
                for split in [0, prefix_len as usize] {
                    let mut builder = SourcemapBuilder::new(Path::new("x.js"), "");
                    builder.update_generated_line_and_column(&output.as_bytes()[..split]);
                    builder.update_generated_line_and_column(output.as_bytes());
                    assert_eq!(
                        (builder.generated_line, builder.generated_column),
                        (expected_line, expected_column),
                        "prefix length {prefix_len}, suffix {suffix:?}, split {split}"
                    );
                    assert_eq!(builder.last_generated_update, output.len());
                }
            }
        }
    }

    #[test]
    fn add_source_mapping_for_name() {
        let source = "abcde";
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), source);
        builder.add_source_mapping_for_name(b"", Span::new(0, 1), &source[..1]);
        builder.add_source_mapping_for_name(b"a", Span::new(1, 2), "c");
        let copied = source[2..3].to_owned();
        builder.add_source_mapping_for_name(b"ac", Span::new(2, 3), &copied);
        builder.add_source_mapping_for_name(b"acc", Span::new(3, 5), &source[3..4]);
        let sm = builder.into_sourcemap();
        let names = sm.get_source_view_tokens().map(|token| token.get_name()).collect::<Vec<_>>();
        assert_eq!(names, [None, Some("b"), None, Some("de")]);
    }

    #[test]
    fn duplicate_source_mappings_preserve_names_and_coordinates() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "first second");
        builder.add_source_mapping(b"", 0, None);
        builder.add_source_mapping(b"(a", 0, Some("first"));
        builder.add_source_mapping(b"(a", 0, Some("ignored"));
        builder.add_source_mapping(b"(a\n", 6, None);
        builder.add_source_mapping(b"(a\nb", 6, Some("second"));
        builder.add_source_mapping(b"(a\nb", 6, None);
        builder.add_source_mapping(b"(a\nb", 6, Some("ignored"));

        let sm = builder.into_sourcemap();
        let tokens = sm
            .get_source_view_tokens()
            .map(|token| {
                (
                    token.get_dst_line(),
                    token.get_dst_col(),
                    token.get_src_line(),
                    token.get_src_col(),
                    token.get_name(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(tokens, [(0, 0, 0, 0, Some("first")), (1, 0, 0, 6, Some("second"))]);
        assert_eq!(sm.get_names().collect::<Vec<_>>(), ["first", "second"]);
    }

    #[test]
    fn add_source_mapping_for_name_from_private_identifier() {
        // A transform can print a plain identifier where the source had a private one.
        // The `#` is part of the region the mapping describes, so it is part of the name recorded.
        let output = b"foo";
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "#foo");
        builder.add_source_mapping_for_name(output, Span::new(0, 4), "foo");
        let sm = builder.into_sourcemap();
        assert_eq!(
            sm.get_source_view_token(0_u32)
                .as_ref()
                .and_then(oxc_sourcemap::SourceViewToken::get_name),
            Some("#foo")
        );
    }

    #[test]
    fn add_source_mapping_for_private_name() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "#a#b");
        builder.add_source_mapping_for_private_name(b"", Span::new(0, 2), "a");
        builder.add_source_mapping_for_private_name(b"#a", Span::new(2, 4), "c");
        let sm = builder.into_sourcemap();
        // The name `#a` not change.
        assert_eq!(
            sm.get_source_view_token(0_u32)
                .as_ref()
                .and_then(oxc_sourcemap::SourceViewToken::get_name),
            None
        );
        // The name `#b` -> `#c`, save `#b` to token, `#` included.
        assert_eq!(
            sm.get_source_view_token(1_u32)
                .as_ref()
                .and_then(oxc_sourcemap::SourceViewToken::get_name),
            Some("#b")
        );
    }

    #[test]
    fn add_source_mapping_for_private_name_from_plain_identifier() {
        // A transform can print a private identifier where the source had a plain one.
        // The token still differs from the source text, so the original name is recorded.
        let output = b"#foo";
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "ffoo");
        builder.add_source_mapping_for_private_name(output, Span::new(0, 4), "foo");
        let sm = builder.into_sourcemap();
        assert_eq!(
            sm.get_source_view_token(0_u32)
                .as_ref()
                .and_then(oxc_sourcemap::SourceViewToken::get_name),
            Some("ffoo")
        );
    }

    #[test]
    fn same_generated_position_keeps_last_mapping() {
        // Nothing is printed between the first two mappings, or between the last two,
        // so the later mapping replaces the earlier one. The name of the later mapping is kept.
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "(c).d (e).f");
        builder.add_source_mapping(b"", 0, None);
        builder.add_source_mapping(b"", 1, None);
        builder.add_source_mapping(b"c.d ", 6, None);
        builder.add_source_mapping(b"c.d ", 7, Some("e"));
        let sm = builder.into_sourcemap();
        let tokens = sm
            .get_source_view_tokens()
            .map(|token| {
                (
                    token.get_dst_line(),
                    token.get_dst_col(),
                    token.get_src_line(),
                    token.get_src_col(),
                    token.get_name(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(tokens, [(0, 0, 0, 1, None), (0, 4, 0, 7, Some("e"))]);
    }

    #[test]
    fn add_source_mapping_for_unordered_position() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), "ab");
        builder.add_source_mapping(b"", 1, None);
        builder.add_source_mapping(b"b", 0, None);
        let sm = builder.into_sourcemap();
        assert_eq!(sm.get_tokens().count(), 2);
    }

    static SOURCE: &str = "a\nbc\ndef";
    static MAPPINGS: &[(u32, u32)] = &[
        (0, 0), // 'a'
        (0, 1), // '\n'
        (1, 0), // 'b'
        (1, 1), // 'c'
        (1, 2), // '\n'
        (2, 0), // 'd'
        (2, 1), // 'e'
        (2, 2), // 'f'
        (2, 3), // EOF
    ];

    #[test]
    fn test_search_original_line_and_column_sequential() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), SOURCE);

        #[expect(clippy::cast_possible_truncation)]
        for (pos, (expected_line, expected_col)) in MAPPINGS.iter().copied().enumerate() {
            let (line, col) = builder.search_original_line_and_column(pos as u32);
            assert_eq!((line, col), (expected_line, expected_col), "Mismatch at position {pos}");
        }
    }

    #[test]
    fn test_search_original_line_and_column_reverse_sequential() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), SOURCE);

        #[expect(clippy::cast_possible_truncation)]
        for (pos, (expected_line, expected_col)) in MAPPINGS.iter().copied().enumerate().rev() {
            let (line, col) = builder.search_original_line_and_column(pos as u32);
            assert_eq!((line, col), (expected_line, expected_col), "Mismatch at position {pos}");
        }
    }

    #[test]
    fn test_search_original_line_and_column_non_sequential() {
        let mut builder = SourcemapBuilder::new(Path::new("x.js"), SOURCE);

        let indexes = [8, 0, 7, 1, 6, 2, 5, 3, 4];

        for pos in indexes {
            let (expected_line, expected_col) = MAPPINGS[pos as usize];
            let (line, col) = builder.search_original_line_and_column(pos);
            assert_eq!((line, col), (expected_line, expected_col), "Mismatch at position {pos}");
        }
    }
}
