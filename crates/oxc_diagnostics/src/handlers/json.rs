use std::fmt::{self, Write};

use crate::{
    Severity,
    protocol::Diagnostic,
    source_impls::{SpanScanner, utf16_column},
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

            if let Some(scanner) = scanner.as_mut()
                && let Some(location) = scanner.read_span(label.span())
            {
                let column =
                    utf16_column(scanner.input(), label.offset() as usize, location.column());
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
fn test_escape() {
    assert_eq!(escape("a\nb").to_string(), r"a\nb");
    assert_eq!(escape("C:\\Oxc").to_string(), r"C:\\Oxc");
}

#[test]
fn columns_count_utf16_code_units() {
    use oxc_span::Span;

    use crate::{NamedSource, OxcDiagnostic};

    fn render(source: &str, span: Span) -> String {
        let diagnostic = OxcDiagnostic::error("Something went wrong")
            .with_label(span)
            .with_source_code(NamedSource::new("file.js", source.to_string()));
        let mut output = String::new();
        JSONReportHandler::new().render_report(&mut output, diagnostic.as_ref()).unwrap();
        output
    }

    // The offset stays in UTF-8 bytes.
    let output = render("const s = \"ねこ\"; debugger;", Span::sized(20, 8));
    assert!(output.contains(r#""offset": 20,"length": 8,"line": 1,"column": 17"#), "{output}");
    let output = render("const s = \"😀\"; debugger;", Span::sized(18, 8));
    assert!(output.contains(r#""offset": 18,"length": 8,"line": 1,"column": 17"#), "{output}");
    let output = render("\u{feff}debugger;", Span::sized(3, 8));
    assert!(output.contains(r#""offset": 3,"length": 8,"line": 1,"column": 1"#), "{output}");
    // An offset between a CR and an LF has the column of the CR.
    let output = render("ねこ\r\ndebugger;", Span::sized(7, 1));
    assert!(output.contains(r#""offset": 7,"length": 1,"line": 1,"column": 3"#), "{output}");
}
