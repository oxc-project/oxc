use std::{
    env,
    io::{self, BufWriter},
    path::PathBuf,
};

use oxc_allocator::Allocator;
use oxc_diagnostics::GraphicalReportHandler;
use oxc_formatter::{Source, SourceType};

use super::{CliRunResult, FormatCommand, Mode, reporter::wrap_diagnostics};
use crate::core::{
    ConfigScopes, ExternalServices, FormatResult, JsConfigLoaderCb, ResolveOutcome,
    SourceFormatter, build_global_ignore_matchers, is_ignored, resolve_ignore_paths, utils,
};

pub struct StdinRunner {
    options: FormatCommand,
    cwd: PathBuf,
    js_config_loader: JsConfigLoaderCb,
    external_services: ExternalServices,
}

impl StdinRunner {
    /// Creates a new StdinRunner instance.
    ///
    /// # Panics
    /// Panics if the current working directory cannot be determined.
    pub fn new(
        options: FormatCommand,
        js_config_loader: JsConfigLoaderCb,
        external_services: ExternalServices,
    ) -> Self {
        Self {
            options,
            cwd: env::current_dir().expect("Failed to get current working directory"),
            js_config_loader,
            external_services,
        }
    }

    pub fn run(self) -> CliRunResult {
        let stdout = &mut BufWriter::new(io::stdout());
        let stderr = &mut BufWriter::new(io::stderr());

        let cwd = self.cwd;
        let FormatCommand { mode, config_options, ignore_options, .. } = self.options;

        let Mode::Stdin(filepath) = mode else {
            unreachable!("`StdinRunner::run()` called with non-Stdin mode");
        };
        // Single threaded for stdin formatting
        let num_of_threads = 1;

        // Read stdin directly into the arena
        let allocator = Allocator::default();
        let stdin = io::stdin().lock();
        let source = Source::read_from_reader(stdin, SourceType::default(), &allocator);
        let source = match source {
            Ok(source) => source,
            Err(err) => {
                utils::print_and_flush(stderr, &format!("Failed to read from stdin: {err}\n"));
                return CliRunResult::InvalidOptionConfig;
            }
        };

        let config_scopes = match ConfigScopes::load(
            &cwd,
            config_options.config.as_deref(),
            config_options.use_nested_configs(),
            Some(&self.js_config_loader),
        ) {
            Ok(scopes) => scopes,
            Err(err) => {
                utils::print_and_flush(stderr, &format!("{err}\n"));
                return CliRunResult::InvalidOptionConfig;
            }
        };

        // Use `block_in_place()` to avoid nested async runtime access
        if let Err(err) =
            tokio::task::block_in_place(|| self.external_services.init(num_of_threads))
        {
            utils::print_and_flush(stderr, &format!("Failed to setup external services.\n{err}\n"));
            return CliRunResult::InvalidOptionConfig;
        }

        // Resolve filepath to absolute for nested config resolution and ignore check
        let filepath = utils::normalize_relative_path(&cwd, &filepath);

        // Check if the file is ignored by tool-ignores, unless `--no-ignore` disables the `cli` kind.
        // `.gitignore` is deliberately not consulted, stdin is an explicitly requested document.
        // Checked before resolving the scope, so configs under ignored dirs are never loaded.
        let global_matchers = if ignore_options.no_ignore.cli {
            vec![]
        } else {
            match resolve_ignore_paths(&cwd, &ignore_options.ignore_path)
                .and_then(|paths| build_global_ignore_matchers(&cwd, &[], &paths))
            {
                Ok(matchers) => matchers,
                Err(err) => {
                    utils::print_and_flush(stderr, &format!("{err}\n"));
                    return CliRunResult::InvalidOptionConfig;
                }
            }
        };
        if is_ignored(&global_matchers, &filepath, false, true) {
            utils::print_and_flush(stdout, source.as_bytes());
            return CliRunResult::FormatSucceeded;
        }

        let config_resolver = match config_scopes.resolve(&filepath) {
            Ok(resolved) => resolved,
            Err(err) => {
                utils::print_and_flush(
                    stderr,
                    &format!("Failed to load configuration file.\n{err}\n"),
                );
                return CliRunResult::InvalidOptionConfig;
            }
        };
        // Then config's `ignorePatterns`, unless `--no-ignore` disables the `config` kind
        if !ignore_options.no_ignore.config && config_resolver.is_path_ignored(&filepath, false) {
            utils::print_and_flush(stdout, source.as_bytes());
            return CliRunResult::FormatSucceeded;
        }

        let Some(strategy) = config_resolver.classify(&filepath, None) else {
            utils::print_and_flush(stderr, "Unsupported file type for stdin-filepath\n");
            return CliRunResult::InvalidOptionConfig;
        };
        let plan = match config_resolver.resolve(&filepath, strategy) {
            Ok(ResolveOutcome::Format(plan)) => plan,
            Ok(ResolveOutcome::MissingPlugin(_)) => {
                utils::print_and_flush(stdout, source.as_bytes());
                return CliRunResult::FormatSucceeded;
            }
            Err(err) => {
                utils::print_and_flush(stderr, &format!("{err}\n"));
                return CliRunResult::InvalidOptionConfig;
            }
        };

        let source_formatter =
            SourceFormatter::new().with_external_services(Some(self.external_services));

        // Use `block_in_place()` to avoid nested async runtime access
        match tokio::task::block_in_place(|| source_formatter.format(source, plan)) {
            FormatResult::Success { code, .. } => {
                utils::print_and_flush(stdout, &code);
                CliRunResult::FormatSucceeded
            }
            FormatResult::Error { source_text, diagnostics } => {
                let handler = GraphicalReportHandler::new();
                let mut output = String::new();
                for error in wrap_diagnostics(&cwd, &filepath, source_text, diagnostics) {
                    // Writing to `String` never fails
                    let _ = handler.render_report(&mut output, error.as_ref());
                }
                utils::print_and_flush(stderr, &output);
                CliRunResult::FormatFailed
            }
        }
    }
}
