use std::{path::Path, sync::Arc};

use oxc_diagnostics::{
    DiagnosticService, Error, GraphicalReportHandler, OxcDiagnostic, SourceCode,
    reporter::{DiagnosticReporter, DiagnosticResult},
};

// This reporter is used with stderr and displays diagnostics only in a graphical way.
// For stdout, we display them manually in `format.rs`.

#[derive(Debug)]
pub struct DefaultReporter {
    handler: GraphicalReportHandler,
    diagnostics: Vec<Error>,
}

impl Default for DefaultReporter {
    fn default() -> Self {
        Self { handler: GraphicalReportHandler::new(), diagnostics: Vec::new() }
    }
}

impl DiagnosticReporter for DefaultReporter {
    fn render_error(&mut self, error: Error) -> Option<String> {
        // Collect diagnostics for rendering in finish() at once
        self.diagnostics.push(error);
        None
    }

    fn finish(&mut self, _result: &DiagnosticResult) -> Option<String> {
        let mut output = String::new();

        // Render all diagnostics (errors only, no warnings)
        for diagnostic in &self.diagnostics {
            self.handler.render_report(&mut output, diagnostic.as_ref()).unwrap();
        }

        Some(output)
    }
}

/// [`DiagnosticService::wrap_diagnostics`],
/// which also adds the path to the message of each diagnostic without labels.
///
/// Such a diagnostic is reported without a code frame, which is what shows the path otherwise.
/// The path goes at the end of the first line, as the rest may be a code frame (e.g. Prettier's).
pub(super) fn wrap_diagnostics(
    cwd: &Path,
    path: &Path,
    source_text: &str,
    diagnostics: Vec<OxcDiagnostic>,
) -> Vec<Error> {
    let source = DiagnosticService::named_source(cwd, path, source_text);
    let display_path = source.name().unwrap_or_default();
    diagnostics
        .into_iter()
        .map(|mut err| {
            if err.labels.is_empty() {
                let (first_line, rest) =
                    err.message.split_at(err.message.find('\n').unwrap_or(err.message.len()));
                let first_line = first_line.trim_end_matches('.');
                err.message = format!("{first_line}: {display_path}{rest}").into();
            }
            err.with_source_code(Arc::clone(&source))
        })
        .collect()
}
