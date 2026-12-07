use std::{
    fs,
    path::Path,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

use cow_utils::CowUtils;
use rayon::prelude::*;
use tracing::debug_span;

use oxc_allocator::AllocatorPool;
use oxc_diagnostics::{DiagnosticSender, DiagnosticService, Error, OxcDiagnostic, SourceCode};
use oxc_formatter::{Source, SourceType};

use super::command::OutputMode;
use crate::core::{FormatPlan, FormatResult, SourceFormatter};

pub enum SuccessResult {
    /// Path with elapsed time, only measured in check mode
    Changed(String, Option<Duration>),
    Unchanged,
}

pub struct FormatService {
    cwd: Box<Path>,
    format_mode: OutputMode,
    formatter: SourceFormatter,
    /// Pool of allocators. Each file is read into an allocator from the pool, and formatted in it.
    allocator_pool: AllocatorPool,
}

impl FormatService {
    /// Create a [`FormatService`].
    ///
    /// `num_of_threads` is the number of threads which files are formatted on.
    pub fn new<T>(
        cwd: T,
        format_mode: OutputMode,
        formatter: SourceFormatter,
        num_of_threads: usize,
    ) -> Self
    where
        T: Into<Box<Path>>,
    {
        let allocator_pool = AllocatorPool::new(num_of_threads);
        Self { cwd: cwd.into(), format_mode, formatter, allocator_pool }
    }

    /// Process entries as they are received from the channel
    pub fn run_streaming(
        &self,
        rx_entry: mpsc::Receiver<FormatPlan>,
        tx_error: &DiagnosticSender,
        tx_success: &mpsc::Sender<SuccessResult>,
    ) {
        rx_entry.into_iter().par_bridge().for_each(|plan| {
            let start_time = matches!(self.format_mode, OutputMode::Check).then(Instant::now);

            let path = Arc::clone(&plan.path);
            // Read the file directly into the arena
            let allocator = self.allocator_pool.get();
            let source = debug_span!("oxfmt::read", path = %path.display()).in_scope(|| {
                Source::read_from_file_with_source_type(&path, SourceType::default(), &allocator)
            });
            let Ok(source) = source else {
                let error = OxcDiagnostic::error("Failed to read file");
                let _ = tx_error.send(wrap_diagnostics(&self.cwd, &path, "", vec![error]));
                return;
            };

            let (code, is_changed) = match self.formatter.format(source, plan) {
                FormatResult::Success { code, is_changed, .. } => (code, is_changed),
                FormatResult::Error { source_text, diagnostics } => {
                    let _ =
                        tx_error.send(wrap_diagnostics(&self.cwd, &path, source_text, diagnostics));
                    return;
                }
            };

            // Write back if needed
            if matches!(self.format_mode, OutputMode::Write) && is_changed {
                match fs::write(&path, &code) {
                    Ok(()) => (),
                    Err(err) => {
                        let diagnostics = DiagnosticService::wrap_diagnostics(
                            self.cwd.clone(),
                            &path,
                            "",
                            vec![OxcDiagnostic::error(format!(
                                "Failed to save '{}': {err}",
                                path.display()
                            ))],
                        );
                        let _ = tx_error.send(diagnostics);
                        return;
                    }
                }
            }

            // Report result
            let result = match (&self.format_mode, is_changed) {
                (OutputMode::Check | OutputMode::ListDifferent, true) => {
                    let display_path = path
                        // Show path relative to `cwd` for cleaner output
                        .strip_prefix(&self.cwd)
                        .unwrap_or(path.as_ref())
                        .to_string_lossy()
                        // Normalize path separators for consistent output across platforms
                        .cow_replace('\\', "/")
                        .to_string();

                    let elapsed = start_time.map(|start| start.elapsed());
                    SuccessResult::Changed(display_path, elapsed)
                }
                _ => SuccessResult::Unchanged,
            };
            let _ = tx_success.send(result);
        });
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
