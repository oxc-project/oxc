//! [Reporters](DiagnosticReporter) for rendering and writing diagnostics.

use crate::{
    Error, Severity,
    source_impls::{LineBreaks, utf16_len},
};

/// Reporters are responsible for rendering diagnostics to some format and writing them to some
/// form of output stream.
///
/// Reporters get used by [`DiagnosticService`](crate::service::DiagnosticService) when they
/// receive diagnostics.
///
/// ## Example
/// ```rust,ignore
/// use oxc_diagnostics::{DiagnosticReporter, Error, Severity};
///
/// #[derive(Default)]
/// pub struct BufferedReporter;
///
/// impl DiagnosticReporter for BufferedReporter {
///     // render the finished output, some reporters will store the errors in memory
///     // to output all diagnostics at the end
///     fn finish(&mut self) -> Option<String> {
///         None
///     }
///
///     // render diagnostics to a simple Apache-like log format
///     fn render_error(&mut self, error: Error) -> Option<String> {
///         let level = match error.severity().unwrap_or_default() {
///             Severity::Error => "ERROR",
///             Severity::Warning => "WARN",
///             Severity::Advice => "INFO",
///         };
///         let rendered = format!("[{level}]: {error}");
///
///         Some(rendered)
///     }
/// }
/// ```
pub trait DiagnosticReporter {
    /// Lifecycle hook that gets called when no more diagnostics will be reported.
    ///
    /// Some reporters (e.g. `JSONReporter`) store all diagnostics in memory, then write them
    /// all at once.
    ///
    /// While this method _should_ only ever be called a single time, this is not a guarantee
    /// upheld in Oxc's API. Do not rely on this behavior.
    fn finish(&mut self, result: &DiagnosticResult) -> Option<String>;

    /// Whether [`DiagnosticService`](crate::service::DiagnosticService) should replace very long
    /// rendered lines with the synthetic "minified file" warning.
    ///
    /// Human-readable reporters generally want this behavior to avoid dumping unreadable output.
    /// Machine-readable or intentionally single-line reporters should disable it.
    fn supports_minified_file_fallback(&self) -> bool {
        true
    }

    /// Render diagnostics in order, delegating to [`render_error`](Self::render_error) by default.
    fn render_errors(&mut self, errors: Vec<Error>, emit: &mut dyn FnMut(&str)) {
        for error in errors {
            if let Some(rendered) = self.render_error(error) {
                emit(&rendered);
            }
        }
    }

    /// Render diagnostics until `keep` rejects a rendered report.
    fn render_errors_until(
        &mut self,
        errors: Vec<Error>,
        keep: &mut dyn FnMut(Option<&str>, &str) -> bool,
    ) {
        for error in errors {
            let source_name =
                error.source_code().and_then(|source| source.name()).map(ToString::to_string);
            if let Some(rendered) = self.render_error(error)
                && !keep(source_name.as_deref(), &rendered)
            {
                break;
            }
        }
    }

    /// Render a diagnostic into this reporter's desired format. For example, a JSONLinesReporter
    /// might return a stringified JSON object on a single line. Returns [`None`] to skip reporting
    /// of this diagnostic.
    ///
    /// Reporters should use this method to write diagnostics to their output stream.
    fn render_error(&mut self, error: Error) -> Option<String>;
}

/// DiagnosticResult will be submitted to the Reporter when the [`DiagnosticService`](crate::service::DiagnosticService)
/// is finished receiving all files
#[derive(Default, Debug)]
pub struct DiagnosticResult {
    /// Total number of warnings received
    warnings_count: usize,

    /// Total number of errors received
    errors_count: usize,

    /// Did the threshold for warnings exceeded the max_warnings?
    /// ToDo: We giving the input from outside, let the owner calculate the result
    max_warnings_exceeded: bool,
}

impl DiagnosticResult {
    pub fn new(warnings_count: usize, errors_count: usize, max_warnings_exceeded: bool) -> Self {
        Self { warnings_count, errors_count, max_warnings_exceeded }
    }

    /// Get the number of warning-level diagnostics received.
    pub fn warnings_count(&self) -> usize {
        self.warnings_count
    }

    /// Get the number of error-level diagnostics received.
    pub fn errors_count(&self) -> usize {
        self.errors_count
    }

    /// Did the threshold for warnings exceeded the max_warnings?
    pub fn max_warnings_exceeded(&self) -> bool {
        self.max_warnings_exceeded
    }
}

#[derive(Debug)]
pub struct Info {
    pub start: InfoPosition,
    pub end: InfoPosition,
    pub filename: String,
    pub message: String,
    pub severity: Severity,
    pub rule_id: Option<String>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct InfoPosition {
    /// 1-indexed line.
    pub line: usize,
    /// 1-indexed column, in UTF-16 code units.
    pub column: usize,
}

/// A position in a source. Later positions are found from here instead of from the top of the file.
#[derive(Clone, Copy)]
struct LineCursor<'a> {
    data: &'a [u8],
    /// Never between the CR and the LF of a CRLF.
    offset: usize,
    line: usize,
    line_start: usize,
    /// UTF-16 code units between `line_start` and `offset`.
    column: usize,
}

impl<'a> LineCursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0, line: 1, line_start: 0, column: 0 }
    }

    /// Move to `offset`, which must not be past the end of the source. Only an offset on an earlier
    /// line reads the source from the top again.
    fn seek(self, mut offset: usize) -> Self {
        let data = self.data;
        if offset > 0 && data[offset - 1] == b'\r' && data.get(offset) == Some(&b'\n') {
            offset -= 1;
        }

        let mut cursor = if offset < self.line_start { Self::new(data) } else { self };
        let unread = cursor.offset.min(offset);
        let line = cursor.line;
        for line_break in LineBreaks::new(&data[unread..offset]) {
            cursor.line += 1;
            cursor.line_start = unread + line_break.next_line_start();
        }
        // Further along the same line, only the text since the last position is new. Otherwise
        // count the line up to `offset`.
        cursor.column = if cursor.line == line && cursor.offset <= offset {
            cursor.column + utf16_len(&data[cursor.offset..offset])
        } else {
            utf16_len(&data[cursor.line_start..offset])
        };
        cursor.offset = offset;
        cursor
    }

    fn position(&self) -> InfoPosition {
        InfoPosition { line: self.line, column: self.column + 1 }
    }
}

impl Info {
    pub fn new(diagnostic: &Error) -> Self {
        Self::with_cursor(diagnostic, &mut None)
    }

    /// The [`Info`] of each diagnostic, in order. Prefer this over calling [`Info::new`] for each
    /// one: consecutive diagnostics for the same source share one pass over its lines.
    pub fn from_diagnostics(diagnostics: &[Error]) -> impl Iterator<Item = Self> {
        let mut cursor = None;
        diagnostics.iter().map(move |diagnostic| Self::with_cursor(diagnostic, &mut cursor))
    }

    fn with_cursor<'a>(diagnostic: &'a Error, cursor: &mut Option<LineCursor<'a>>) -> Self {
        let mut start = InfoPosition { line: 0, column: 0 };
        let mut end = InfoPosition { line: 0, column: 0 };
        let mut filename = String::new();
        let mut message = String::new();
        let mut severity = Severity::Warning;
        let rule_id = diagnostic.code().map(|code| code.to_string());

        if let Some(source) = diagnostic.source_code() {
            if let Some(name) = source.name() {
                filename = name.to_string();
            }

            if let Some(label) = diagnostic.labels().first()
                && let Ok(start_offset) = usize::try_from(label.offset())
                && let Some(end_offset) = label.offset().checked_add(label.len())
                && let Ok(end_offset) = usize::try_from(end_offset)
                && source.data().get(start_offset..end_offset).is_some()
            {
                let data = source.data();
                // The cursor borrows its source, so an equal address is the same live source.
                let start_cursor = cursor
                    .filter(|cursor| std::ptr::eq(cursor.data, data))
                    .unwrap_or_else(|| LineCursor::new(data))
                    .seek(start_offset);
                // Continue from the start: the next diagnostic may be inside this one.
                *cursor = Some(start_cursor);
                start = start_cursor.position();
                end = start_cursor.seek(end_offset).position();

                if matches!(diagnostic.severity(), Some(Severity::Error)) {
                    severity = Severity::Error;
                }

                message = diagnostic.to_string();
            }
        }

        Self { start, end, filename, message, severity, rule_id }
    }
}

#[cfg(test)]
mod test {
    use std::sync::Arc;

    use oxc_span::Span;

    use crate::{Error, NamedSource, OxcDiagnostic, SourceCode};

    use super::Info;

    #[test]
    fn includes_source_name_for_unlabelled_diagnostic() {
        let error: Error = OxcDiagnostic::error("Something went wrong")
            .with_source_code(NamedSource::new("file.js", ""));

        assert_eq!(Info::new(&error).filename, "file.js");
    }

    #[test]
    fn columns_count_utf16_code_units() {
        // Each line has `debugger` at column 17, after a string holding ASCII, two
        // 3-byte characters, and one 4-byte character (a surrogate pair).
        let source =
            "const a = 'ab'; debugger;\nconst b = '––'; debugger;\nconst c = '😀'; debugger;";

        for (line, start) in source.match_indices("debugger").map(|(start, _)| start).enumerate() {
            let start = u32::try_from(start).unwrap();
            let error: Error = OxcDiagnostic::error("`debugger` statement is not allowed")
                .with_label(Span::sized(start, 8))
                .with_source_code(NamedSource::new("file.js", source));
            let info = Info::new(&error);

            assert_eq!((info.start.line, info.start.column), (line + 1, 17));
            assert_eq!((info.end.line, info.end.column), (line + 1, 25));
        }
    }

    /// Reads from the top for every offset. Returns the line and the column, which is in UTF-16
    /// code units.
    fn direct_scan(source: &str, offset: usize) -> (usize, usize) {
        let bytes = source.as_bytes();
        let is_crlf = |index: usize| bytes[index..].starts_with(b"\r\n");
        let offset = if offset > 0 && is_crlf(offset - 1) { offset - 1 } else { offset };
        let (mut line, mut column) = (1, 1);
        for (index, &byte) in bytes[..offset].iter().enumerate() {
            if byte == b'\n' || (byte == b'\r' && !is_crlf(index)) {
                (line, column) = (line + 1, 1);
            } else if let Some(character) = source.get(index..).and_then(|rest| rest.chars().next())
            {
                // A character counts once, at its first byte. `get` is `None` inside one.
                column += character.len_utf16();
            }
        }
        (line, column)
    }

    #[test]
    fn shared_line_lookup_matches_direct_scan() {
        // Every source has the same name, and the last two also have the same length.
        let sources = [
            "",
            "\n",
            "\r\n",
            "no line break",
            "\n\na\nbc\n\n",
            "a\r\nbc\r\n\r\nd",
            "a\rbc\r\rd\r",
            "a\n\r\nb\r\r\nc\n\rd\r\n",
            "\u{feff}\u{e9}\r\n\u{1f980}\n\u{306d}\r\u{2028}x",
            "one\ntwo\r\nthree\n",
            "one two\r\rthree\n",
        ]
        .map(|text| Arc::new(NamedSource::new("file.js".to_string(), text)));

        // Every range in every source: by start, then by end, so later lines come first too.
        let mut labels = vec![];
        for (index, source) in sources.iter().enumerate() {
            let len = source.data().len();
            let ranges = (0..=len).flat_map(|a| (0..=len).map(move |b| (a, b)));
            labels.extend(ranges.clone().filter(|(a, b)| a <= b).map(|(a, b)| (index, a, b)));
            labels.extend(ranges.filter(|(a, b)| a >= b).map(|(a, b)| (index, b, a)));
        }
        let reversed = labels.iter().copied().rev().collect::<Vec<_>>();
        // Jumps between sources and lines on every step.
        let scattered =
            (0..labels.len()).map(|i| labels[i * 7919 % labels.len()]).collect::<Vec<_>>();

        for labels in [labels, reversed, scattered] {
            let errors = labels
                .iter()
                .map(|&(index, start, end)| {
                    let span =
                        Span::new(u32::try_from(start).unwrap(), u32::try_from(end).unwrap());
                    OxcDiagnostic::error("Something went wrong")
                        .with_label(span)
                        .with_source_code(Arc::clone(&sources[index]))
                })
                .collect::<Vec<Error>>();

            let mut infos = Info::from_diagnostics(&errors);
            for ((index, start, end), error) in labels.into_iter().zip(&errors) {
                let text = std::str::from_utf8(sources[index].data()).unwrap();
                let expected = (direct_scan(text, start), direct_scan(text, end));
                for info in [infos.next().unwrap(), Info::new(error)] {
                    assert_eq!(
                        ((info.start.line, info.start.column), (info.end.line, info.end.column)),
                        expected,
                        "source {text:?}, label {start}..{end}"
                    );
                }
            }
            assert!(infos.next().is_none());
        }
    }
}
