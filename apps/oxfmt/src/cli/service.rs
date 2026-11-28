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
use oxc_diagnostics::{DiagnosticSender, DiagnosticService};

use super::command::OutputMode;
use crate::core::{FormatPlan, FormatResult, SourceFormatter, utils};

pub enum SuccessResult {
    /// Path with elapsed time, only measured in check mode
    Changed(String, Option<Duration>),
    Unchanged,
}

pub struct FormatService {
    cwd: Box<Path>,
    format_mode: OutputMode,
    formatter: SourceFormatter,
    /// Pool of allocators. Each file is formatted in an allocator from the pool.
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
            let Ok(source_text) = debug_span!("oxfmt::read", path = %path.display())
                .in_scope(|| utils::read_to_string(&path))
            else {
                // This happens if binary file is attempted to be formatted
                // e.g. `.ts` for MPEG-TS video file
                let diagnostics = DiagnosticService::wrap_diagnostics(
                    self.cwd.clone(),
                    &path,
                    "",
                    vec![
                        oxc_diagnostics::OxcDiagnostic::error(format!(
                            "Failed to read file: {}",
                            path.display()
                        ))
                        .with_help("This may be due to the file being a binary or inaccessible."),
                    ],
                );
                let _ = tx_error.send(diagnostics);
                return;
            };

            let allocator = self.allocator_pool.get();
            let (code, is_changed) = match self.formatter.format(&source_text, plan, &allocator) {
                FormatResult::Success { code, is_changed } => (code, is_changed),
                FormatResult::Error(diagnostics) => {
                    let errors = DiagnosticService::wrap_diagnostics(
                        self.cwd.clone(),
                        &path,
                        &source_text,
                        diagnostics,
                    );
                    let _ = tx_error.send(errors);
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
                            vec![oxc_diagnostics::OxcDiagnostic::error(format!(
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
