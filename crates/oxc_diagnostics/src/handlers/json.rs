use std::fmt::{self, Write};

use crate::{
    Severity,
    protocol::Diagnostic,
    source_impls::{SpanScanner, utf16_len},
};

/// Renders diagnostics as machine-readable JSON.
#[derive(Debug, Clone, Default)]
pub struct JSONReportHandler;

impl JSONReportHandler {
    /// Create a new [`JSONReportHandler`]. There are no customization
    /// options.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

struct Escape<'a>(&'a str);

impl fmt::Display for Escape<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for character in self.0.chars() {
            match character {
                '\\' => f.write_str(r"\\")?,
                '"' => f.write_str(r#"\""#)?,
                '\r' => f.write_str(r"\r")?,
                '\n' => f.write_str(r"\n")?,
                '\t' => f.write_str(r"\t")?,
                '\u{08}' => f.write_str(r"\b")?,
                '\u{0c}' => f.write_str(r"\f")?,
                '\u{00}'..='\u{1f}' => write!(f, r"\u{:04x}", character as u32)?,
                _ => f.write_char(character)?,
            }
        }
        Ok(())
    }
}

const fn escape(input: &'_ str) -> Escape<'_> {
    Escape(input)
}

impl JSONReportHandler {
    /// Render a [`Diagnostic`].
    ///
    /// # Errors
    ///
    /// Returns an error when writing the rendered report fails.
    #[expect(clippy::unused_self, reason = "keeps a consistent renderer API")]
    pub fn render_report(
        &self,
        f: &mut impl fmt::Write,
        diagnostic: &dyn Diagnostic,
    ) -> fmt::Result {
        write!(f, r#"{{"message": "{}","#, escape(&diagnostic.to_string()))?;
        if let Some(code) = diagnostic.code() {
            write!(f, r#""code": "{}","#, escape(&code))?;
        }
        let severity = match diagnostic.severity() {
            Some(Severity::Error) | None => "error",
            Some(Severity::Warning) => "warning",
            Some(Severity::Advice) => "advice",
        };
        write!(f, r#""severity": "{severity}","#)?;
        if let Some(url) = diagnostic.url() {
            write!(f, r#""url": "{}","#, escape(&url))?;
        }
        if let Some(help) = diagnostic.help() {
            write!(f, r#""help": "{}","#, escape(&help))?;
        }
        if let Some(note) = diagnostic.note() {
            write!(f, r#""note": "{}","#, escape(&note))?;
        }
        let source = diagnostic.source_code();
        if let Some(source) = source {
            write!(f, r#""filename": "{}","#, escape(source.name().unwrap_or_default()))?;
        }
        f.write_str(r#""labels": ["#)?;
        let mut scanner = source.map(|source| SpanScanner::new(source.data(), 0, 0));
        for (index, label) in diagnostic.labels().iter().enumerate() {
            if index > 0 {
                f.write_char(',')?;
            }
            f.write_char('{')?;
            if let Some(label_name) = label.label() {
                write!(f, r#""label": "{}","#, escape(label_name))?;
            }
            f.write_str(r#""span": {"#)?;
            write!(f, r#""offset": {},"#, label.offset())?;
            write!(f, r#""length": {},"#, label.len())?;

            if let Some(location) =
                scanner.as_mut().and_then(|scanner| scanner.read_span(label.span()))
            {
                // `location.column()` is the label's byte distance from the start of
                // its line. Report it in UTF-16 code units instead.
                let byte_column = location.column();
                let start = label.offset() as usize;
                let column = source
                    .and_then(|source| source.data().get(start.checked_sub(byte_column)?..start))
                    .map_or(byte_column, utf16_len);
                write!(f, r#""line": {},"#, location.line() + 1)?;
                write!(f, r#""column": {}"#, column + 1)?;
            } else {
                f.write_str(r#""line": null,"column": null"#)?;
            }

            f.write_str("}}")?;
        }
        f.write_str("]}")
    }
}

#[test]
fn test_column_counts_utf16_code_units() {
    use oxc_span::Span;

    use crate::{Error, NamedSource, OxcDiagnostic};

    // On line 2, a 4-byte character (a surrogate pair) and a 3-byte character
    // precede `debugger`.
    let source = "let a;\nconst b = '😀–'; debugger;";
    let start = u32::try_from(source.find("debugger").unwrap()).unwrap();
    let error: Error = OxcDiagnostic::error("message")
        .with_label(Span::sized(start, 8))
        .with_source_code(NamedSource::new("file.js", source));

    let mut output = String::new();
    JSONReportHandler::new().render_report(&mut output, error.as_ref()).unwrap();

    assert_eq!(
        output,
        r#"{"message": "message","severity": "error","filename": "file.js","labels": [{"span": {"offset": 28,"length": 8,"line": 2,"column": 18}}]}"#
    );
}

#[test]
fn test_escape() {
    assert_eq!(escape("a\nb").to_string(), r"a\nb");
    assert_eq!(escape("C:\\Oxc").to_string(), r"C:\\Oxc");
}
