use std::{
    env,
    fmt::Debug,
    io::{ErrorKind, Write},
    path::{Path, PathBuf, absolute},
    time::Instant,
};

use cow_utils::CowUtils;
use ignore::{gitignore::Gitignore, overrides::OverrideBuilder};

use oxc_config::GitignoreChecker;
use oxc_diagnostics::{
    DiagnosticSender, DiagnosticService, GraphicalReportHandler, GraphicalTheme, OxcDiagnostic,
};
use oxc_linter::{
    AllowWarnDeny, ConfigBuilderError, ConfigStore, ExternalLinter, ExternalPluginStore,
    InvalidFilterKind, LintFilter, LintOptions, LintRunError, LintRunner, LintServiceOptions,
    Linter, OxlintSuppressionFileAction, RuleTimingStore, SuppressionManager,
};

#[cfg(feature = "napi")]
use crate::js_config::JsConfigLoaderCb;
use crate::{
    cli::{CliRunResult, DebugOption, LintCommand, MiscOptions, WarningOptions},
    config_loader::{
        CliConfigLoadError, ConfigLoadError, ConfigLoader, LoadedConfigs, RunOverrides,
        config_discovery, config_display_path,
    },
    output_formatter::{LintCommandInfo, OutputFormatter},
    walk::Walk,
};
use oxc_linter::LintIgnoreMatcher;

pub struct CliRunner {
    options: LintCommand,
    cwd: PathBuf,
    external_linter: Option<ExternalLinter>,
    /// Callback for loading JavaScript/TypeScript config files.
    /// This is only available when running via Node.js with NAPI.
    #[cfg(feature = "napi")]
    js_config_loader: Option<JsConfigLoaderCb>,
}

impl Debug for CliRunner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("CliRunner");
        s.field("options", &self.options).field("cwd", &self.cwd).field(
            "external_linter",
            if self.external_linter.is_some() { &"Some(ExternalLinter)" } else { &"None" },
        );
        #[cfg(feature = "napi")]
        s.field(
            "js_config_loader",
            if self.js_config_loader.is_some() { &"Some(JsConfigLoaderCb)" } else { &"None" },
        );
        s.finish()
    }
}

impl CliRunner {
    /// # Panics
    pub fn new(options: LintCommand, external_linter: Option<ExternalLinter>) -> Self {
        Self {
            options,
            cwd: env::current_dir().expect("Failed to get current working directory"),
            external_linter,
            #[cfg(feature = "napi")]
            js_config_loader: None,
        }
    }

    /// # Panics
    pub fn run(self, stdout: &mut dyn Write, stderr: &mut dyn Write) -> CliRunResult {
        let format_str = self.options.output_options.format;
        let debug_files = self.options.output_options.debug.contains(DebugOption::Files);
        let debug_timings = self.options.output_options.debug.contains(DebugOption::Timings);
        let output_formatter = OutputFormatter::new(format_str);
        let config_options = self.options.config_options();

        let LintCommand {
            paths,
            filter,
            basic_options,
            warning_options,
            ignore_options,
            fix_options,
            enable_plugins,
            misc_options,
            disable_nested_config,
            suppression_options,
            ..
        } = self.options;

        if basic_options.init {
            return crate::mode::run_init(&self.cwd, stdout, stderr);
        }

        let external_linter = self.external_linter.as_ref();

        let mut paths = paths;
        let provided_path_count = paths.len();
        let now = Instant::now();

        let filters = match Self::get_filters(filter) {
            Ok(filters) => filters,
            Err((result, message)) => {
                print_and_flush_stdout(stdout, &message);
                return result;
            }
        };

        let handler = if cfg!(any(test, feature = "testing")) {
            GraphicalReportHandler::new_themed(GraphicalTheme::none())
        } else {
            GraphicalReportHandler::new()
        };

        // Absolutizes `p` in place. Skips the extra allocation `absolute()`
        // would otherwise add on top of `cwd.join()` when `p` is already
        // absolute (a common case: many CI/automation scripts pass
        // absolute paths already).
        let absolutize = |p: &Path| -> std::io::Result<PathBuf> {
            if p.is_absolute() { absolute(p) } else { absolute(self.cwd.join(p)) }
        };

        let mut override_builder = None;

        if !ignore_options.no_ignore.cli {
            let mut builder = OverrideBuilder::new(&self.cwd);

            if !ignore_options.ignore_pattern.is_empty() {
                for pattern in &ignore_options.ignore_pattern {
                    // Meaning of ignore pattern is reversed
                    // <https://docs.rs/ignore/latest/ignore/overrides/struct.OverrideBuilder.html#method.add>
                    let pattern = format!("!{pattern}");
                    builder.add(&pattern).unwrap();
                }
            }

            let builder = builder.build().unwrap();

            // The ignore crate whitelists explicit paths, but priority
            // should be given to the ignore file. Many users lint
            // automatically and pass a list of changed files explicitly.
            // To accommodate this, unless `--no-ignore` is passed,
            // pre-filter the paths.
            if !paths.is_empty() {
                let (ignore, _err) = Gitignore::new(&ignore_options.ignore_path);

                paths.retain_mut(|p| {
                    // Try to prepend cwd to all paths
                    let Ok(mut path) = absolutize(p) else {
                        return false;
                    };

                    std::mem::swap(p, &mut path);

                    if path.is_dir() {
                        true
                    } else {
                        !(builder.matched(p, false).is_ignore()
                            || ignore.matched(path, false).is_ignore())
                    }
                });
            }

            override_builder = Some(builder);
        } else if !paths.is_empty() {
            // The block above also absolutizes explicit CLI paths as a
            // side effect of pre-filtering them against ignore rules, but
            // `--no-ignore` skips that block entirely, so relative paths
            // would otherwise reach downstream consumers (e.g. the
            // type-aware tsgolint integration, which requires absolute
            // paths and panics on a relative one) unabsolutized.
            paths.retain_mut(|p| {
                let Ok(mut path) = absolutize(p) else {
                    return false;
                };
                std::mem::swap(p, &mut path);
                true
            });
        }

        if paths.is_empty() && provided_path_count == 0 {
            paths.push(self.cwd.clone());
        }

        // The walker never filters gitignored walk roots (including roots inside a gitignored directory),
        // so filter them here, unless the `vcs` ignore source is disabled.
        // (Aligns with during walk filtering behavior)
        if !ignore_options.no_ignore.vcs {
            let mut gitignore_checker = GitignoreChecker::new();
            paths.retain(|p| !gitignore_checker.is_gitignored_walk_root(p, &self.cwd));
        }

        // If explicit paths were provided but all have been filtered,
        // or the default cwd target is gitignored, return early.
        if paths.is_empty() {
            if debug_files {
                return crate::mode::run_debug_files(
                    std::iter::empty::<&Path>(),
                    &self.cwd,
                    stdout,
                );
            }

            return Self::handle_no_files_found(
                stdout,
                &output_formatter,
                now,
                None,
                misc_options.no_error_on_unmatched_pattern,
            );
        }

        let walker = Walk::new(&paths, &self.cwd, &ignore_options, override_builder);
        let mut paths = walker.paths();

        // NAPI tests build `oxlint` with `testing` feature enabled.
        // In NAPI tests, sort file paths if oxlint is run with `--threads 1`.
        // This guarantees files are linted in a deterministic order.
        //
        // Note: Sorting paths would not be sufficient to guarantee deterministic linting order unless
        // `--threads 1` is also used, because otherwise linting happens in parallel on multiple threads,
        // which also produces non-determinism.
        if cfg!(feature = "testing") && misc_options.threads == Some(1) {
            paths.sort_unstable();
        }

        let mut external_plugin_store = ExternalPluginStore::new(self.external_linter.is_some());

        // Setup JS workspace before loading any configs (config parsing can load JS plugins).
        if let Some(external_linter) = &external_linter {
            let res = (external_linter.create_workspace)(self.cwd.to_string_lossy().into_owned());

            if let Err(err) = res {
                print_and_flush_stdout(stdout, &format!("Failed to setup JS workspace:\n{err}\n"));
                return CliRunResult::JsPluginWorkspaceSetupFailed;
            }
        }

        let search_for_nested_configs = !disable_nested_config &&
            // If the `--config` option is explicitly passed, we should not search for nested config files
            // as the passed config file takes absolute precedence.
            basic_options.config.is_none() &&
            !misc_options.print_config &&
            !self.options.list_rules &&
            config_discovery().nested_configs();

        // `--type-aware` / `--type-check-only` apply type-aware linting to every file, whereas
        // `options.typeAware` in a config only applies to the files that config governs.
        let type_aware_forced = config_options.type_aware == Some(true);
        let type_check_flag = config_options.type_check == Some(true);
        let type_check_only = self.options.type_check_only;
        let run_overrides = RunOverrides::for_cli(type_aware_forced, type_check_flag);

        let mut config_loader =
            ConfigLoader::new(external_linter, &mut external_plugin_store, &filters, None)
                .with_run_overrides(run_overrides);
        #[cfg(feature = "napi")]
        {
            config_loader = config_loader.with_js_config_loader(self.js_config_loader.as_ref());
        }
        let config_result = config_loader.load_root_and_nested(
            &self.cwd,
            basic_options.config.as_ref(),
            &paths,
            search_for_nested_configs,
            &enable_plugins,
        );

        let LoadedConfigs {
            root: root_config,
            root_builder: config_builder,
            nested: nested_configs,
            nested_ignore_patterns,
            // Problems which did not stop the load.
            warnings: mut config_warnings,
        } = match config_result {
            Ok(loaded) => loaded,
            Err(error) => {
                match error {
                    CliConfigLoadError::RootConfig(error) => {
                        print_and_flush_stdout(
                            stdout,
                            &format!(
                                "Failed to parse oxlint configuration file.\n{}\n",
                                render_report(&handler, &error)
                            ),
                        );
                    }
                    CliConfigLoadError::RootConfigBuild(error) => {
                        print_and_flush_stdout(
                            stdout,
                            &format!(
                                "Failed to parse oxlint configuration file.\n{}\n",
                                render_config_builder_error(&handler, error)
                            ),
                        );
                    }
                    CliConfigLoadError::NestedConfigs(errors) => {
                        if let Some(error) = errors.into_iter().next() {
                            let message = match &error {
                                ConfigLoadError::Parse { path, error } => {
                                    format!(
                                        "Failed to parse oxlint configuration file at {}.\n{}\n",
                                        path.to_string_lossy().cow_replace('\\', "/"),
                                        render_report(&handler, error)
                                    )
                                }
                                ConfigLoadError::Build { path, error } => {
                                    format!(
                                        "Failed to build configuration from {}.\n{}\n",
                                        path.to_string_lossy().cow_replace('\\', "/"),
                                        render_report(
                                            &handler,
                                            &OxcDiagnostic::error(error.clone())
                                        )
                                    )
                                }
                                ConfigLoadError::JsConfigFileFoundButJsRuntimeNotAvailable => {
                                    "Error: JavaScript/TypeScript config files found but JS runtime not available.\n\
                                     JavaScript/TypeScript config files require running Oxlint via Node.js.\n\
                                     Please use JSON config files (.oxlintrc.json or .oxlintrc.jsonc) instead, or run oxlint via the npm package.\n".to_string()
                                }
                                ConfigLoadError::Diagnostic(error) => {
                                    let report = render_report(&handler, error);
                                    format!("Failed to parse oxlint configuration file.\n{report}\n")
                                }
                            };
                            print_and_flush_stdout(stdout, &message);
                        }
                    }
                }

                return CliRunResult::InvalidOptionConfig;
            }
        };

        // What the root config declares, before the CLI options are merged into it.
        let declared_type_check = config_builder.type_check();
        let lint_config =
            match config_builder.with_options(&config_options).build(&mut external_plugin_store) {
                Ok(config) => config,
                Err(e) => {
                    print_and_flush_stdout(
                        stdout,
                        &format!(
                            "Failed to build configuration.\n{}\n",
                            render_config_builder_error(&handler, e)
                        ),
                    );
                    return CliRunResult::InvalidOptionConfig;
                }
            };

        if self.options.list_rules && !misc_options.print_config {
            return crate::mode::run_rules(&lint_config, &output_formatter, stdout);
        }

        let mut files_to_lint = paths;
        if !ignore_options.no_ignore.config {
            let ignore_matcher = LintIgnoreMatcher::new(
                &root_config.ignore_patterns,
                // Without a config file there are no patterns and the root is never consulted,
                // so the CWD fallback is an arbitrary placeholder.
                root_config.dir().unwrap_or(&self.cwd),
                nested_ignore_patterns,
            );
            files_to_lint.retain(|path| !ignore_matcher.should_ignore(Path::new(path)));
        }

        if debug_files && !misc_options.print_config {
            return crate::mode::run_debug_files(
                files_to_lint.iter().map(|path| Path::new(path.as_ref())),
                &self.cwd,
                stdout,
            );
        }

        // TODO(refactor): pull this into a shared function, so that the language server can use
        // the same functionality.
        let use_cross_module = lint_config.plugins().has_import()
            || nested_configs.values().any(|config| config.plugins().has_import());

        // The loader prepares the root builder; it is built above, once the CLI options are
        // applied, so the warnings which need the root config, or the whole set of configs, are
        // found now. The root's `typeCheck` is the declared one, not the one `--type-check`
        // merged into it.
        config_warnings.extend(ConfigLoader::finish_load(
            &lint_config,
            declared_type_check,
            &nested_configs,
            Some(&self.cwd),
            run_overrides,
        ));

        let config_store = ConfigStore::new(lint_config, nested_configs, external_plugin_store);
        let type_aware = type_aware_forced || config_store.type_aware_enabled();
        // `--type-check` / `--type-check-only` type-check every file, whereas `options.typeCheck`
        // in a config only type-checks the files that config governs.
        let type_check = type_check_flag || config_store.type_check_enabled();

        // Type checking without type-aware linting anywhere type-checks nothing, and is fatal.
        // Once some config, or a flag, enables type-aware linting, a config which sets
        // `options.typeCheck` without `options.typeAware` is only a warning, since the run still
        // lints and type-checks the rest.
        if type_check && !type_aware {
            let message = if type_check_flag {
                "The `--type-check` option requires type-aware linting.\nUse `--type-aware --type-check` or enable `options.typeAware` in your config.\n".to_string()
            } else {
                type_check_without_type_aware_message(
                    &config_store.type_check_config_paths(),
                    &self.cwd,
                )
            };
            print_and_flush_stdout(stdout, &message);
            return CliRunResult::InvalidOptionTypeCheckWithoutTypeAware;
        }
        if type_check_only && fix_options.is_enabled() {
            print_and_flush_stdout(
                stdout,
                "The `--type-check-only` option cannot be used with fix flags.\nRemove `--fix`, `--fix-suggestions`, and `--fix-dangerously`.\n",
            );
            return CliRunResult::InvalidOptionTypeCheckOnlyWithFix;
        }
        if type_check_only
            && (suppression_options.suppress_all || suppression_options.prune_suppressions)
        {
            print_and_flush_stdout(
                stdout,
                "The `--type-check-only` option cannot be used with suppression update flags.\nRemove `--suppress-all` and `--prune-suppressions`.\n",
            );
            return CliRunResult::InvalidOptionTypeCheckOnlyWithSuppressionUpdate;
        }

        if misc_options.print_config {
            return crate::mode::run_print_config(&config_store, stdout);
        }

        // If no external rules, discard `ExternalLinter`
        let mut external_linter = self.external_linter;
        if config_store.external_plugin_store().is_empty() {
            external_linter = None;
        }

        let mut options =
            LintServiceOptions::new(self.cwd.clone()).with_cross_module(use_cross_module);

        let mut suppression_manager = SuppressionManager::load(
            options.cwd(),
            "oxlint-suppressions.json",
            suppression_options.suppress_all,
            suppression_options.prune_suppressions || fix_options.is_enabled(),
        );

        let deny_warnings = config_store.deny_warnings();
        let max_warnings = config_store.max_warnings();

        // The CLI flag overrides the config. `Some(AllowWarnDeny::Allow)` means "explicitly off",
        // `None` means "not set on the CLI", in which case the config which governs each file
        // decides (see `LintRunner::report_unused_directive_for`).
        let report_unused_directives = config_options.report_unused_disable_directives;
        let (mut diagnostic_service, tx_error) = Self::get_diagnostic_service(
            &output_formatter,
            &warning_options,
            &misc_options,
            max_warnings,
        );

        // Non-fatal config problems, reported before the files' diagnostics, by the formats which
        // can carry a problem that is not about a linted file. Whether a config which names
        // type-aware rules without enabling `options.typeAware` is reported depends on
        // `type_aware_forced`. They do not count towards `--deny-warnings` or `--max-warnings`.
        if !config_warnings.is_empty() && output_formatter.reports_config_warnings() {
            let warnings = config_warnings.into_iter().map(Into::into).collect();
            diagnostic_service.report_uncounted(warnings, stdout);
        }

        // Send JS plugins config to JS side
        if let Some(external_linter) = &external_linter {
            let res = config_store.external_plugin_store().setup_rule_configs(
                self.cwd.to_string_lossy().into_owned(),
                None,
                external_linter,
            );
            if let Err(err) = res {
                print_and_flush_stdout(
                    stdout,
                    &format!("Failed to setup JS plugin options:\n{err}\n"),
                );
                return CliRunResult::InvalidOptionConfig;
            }
        }

        let linter = Linter::new(LintOptions::default(), config_store, external_linter)
            .with_fix(fix_options.fix_kind())
            .with_report_unused_directives(report_unused_directives);

        let number_of_files = files_to_lint.len();
        let tsconfig = basic_options.tsconfig;
        if let Some(path) = tsconfig.as_ref() {
            if path.is_file() {
                options = options.with_tsconfig(path);
            } else {
                let path = if path.is_relative() { options.cwd().join(path) } else { path.clone() };

                print_and_flush_stdout(
                    stdout,
                    &format!(
                        "The tsconfig file {:?} does not exist, Please provide a valid tsconfig file.\n",
                        path.to_string_lossy().cow_replace('\\', "/")
                    ),
                );

                return CliRunResult::InvalidOptionTsConfig;
            }
        }

        let number_of_rules =
            if type_check_only { None } else { linter.number_of_rules(type_aware) };

        if number_of_files == 0 {
            return Self::handle_no_files_found(
                stdout,
                &output_formatter,
                now,
                number_of_rules,
                misc_options.no_error_on_unmatched_pattern,
            );
        }

        let cwd = options.cwd().to_path_buf();

        let lint_runner = match LintRunner::builder(options, linter)
            .with_type_aware(type_aware)
            .with_type_aware_forced(type_aware_forced)
            .with_type_check_override(type_check_flag.then_some(true))
            .with_silent(misc_options.silent)
            .with_fix_kind(fix_options.fix_kind())
            .with_type_check_only(type_check_only)
            .with_timings(debug_timings)
            .build()
        {
            Ok(runner) => runner,
            Err(err) => {
                print_and_flush_stdout(stdout, &format!("{err}\n"));
                return CliRunResult::TsGoLintError;
            }
        };

        let diff_manager = suppression_manager.build_diff();

        let rule_timing_store = debug_timings.then(RuleTimingStore::new);

        // Lint on a separate thread, and render the diagnostics on this thread while linting runs.
        // When there are many diagnostics, rendering them after linting would take a large part
        // of the run time, with all the lint threads idle.
        // The diagnostics are rendered into a buffer, and the buffer is written to `stdout` only
        // after linting finishes. So output that JS plugins or `tsgolint` print during linting
        // does not appear between the diagnostics, and a failure to plan type-aware linting
        // prints only its error.
        let (lint_result, diagnostic_result, rendered) = std::thread::scope(|scope| {
            let lint_thread = scope.spawn(|| -> Result<_, String> {
                let (lint_runner, lint_result) = if let Some(rule_timing_store) = &rule_timing_store
                {
                    lint_runner.lint_files::<true>(
                        &files_to_lint,
                        tx_error.clone(),
                        &diff_manager,
                        Some(rule_timing_store),
                    )
                } else {
                    lint_runner.lint_files::<false>(
                        &files_to_lint,
                        tx_error.clone(),
                        &diff_manager,
                        None,
                    )
                };

                let mut type_aware_failed = false;
                match lint_result {
                    Ok(()) => lint_runner.report_unused_directives(&tx_error),
                    Err(LintRunError::Planning(err)) => {
                        // Nothing was linted, so there is nothing to render it alongside and no
                        // run to summarize. Printing an all-clear count here would be incorrect.
                        return Err(err);
                    }
                    Err(LintRunError::Running(_)) => {
                        // The regular pass ran, so its unused directives are still valid. The
                        // failure itself was already reported as a diagnostic on the file it
                        // concerns, by the code which knew which files those were.
                        lint_runner.report_unused_directives(&tx_error);
                        type_aware_failed = true;
                    }
                }

                // A suppression file can contain regular lint rules that were not run in
                // type-check-only mode, so its runtime diff is incomplete and cannot be used to
                // validate the baseline.
                // The same is true when type-aware linting failed part way through.
                let result = if type_check_only || type_aware_failed {
                    Ok(())
                } else {
                    suppression_manager.finalize(diff_manager, &tx_error, &cwd)
                };

                // Close the channel, so that `diagnostic_service.run` returns.
                drop(tx_error);
                Ok((result, type_aware_failed))
            });

            let mut rendered = Vec::new();
            let diagnostic_result = diagnostic_service.run(&mut rendered);
            let lint_result =
                lint_thread.join().unwrap_or_else(|payload| std::panic::resume_unwind(payload));
            (lint_result, diagnostic_result, rendered)
        });

        let (result, type_aware_failed) = match lint_result {
            Ok(outcome) => outcome,
            Err(err) => {
                print_and_flush_stdout(stdout, &format!("{err}\n"));
                return CliRunResult::TsGoLintError;
            }
        };
        write_and_flush(stdout, &rendered);

        let suppress_all_succeeded = suppression_options.suppress_all && result.is_ok();

        let oxlint_suppression_file_action = if let Err(report_suppression_error) = result {
            OxlintSuppressionFileAction::UnableToPerformFsOperation(report_suppression_error)
        } else {
            suppression_manager.file_action
        };

        let has_unpruned_suppressions = matches!(
            oxlint_suppression_file_action,
            OxlintSuppressionFileAction::HasUnprunedSuppressions
        );

        if let Some(end) = output_formatter.lint_command_info(&LintCommandInfo {
            number_of_files,
            number_of_rules,
            threads_count: rayon::current_num_threads(),
            start_time: now.elapsed(),
            oxlint_suppression_file_action,
            rule_timings: rule_timing_store.as_ref().map(|store| {
                crate::output_formatter::RuleTimings {
                    records: store.collect(),
                    js_plugin_runtime: store.js_plugin_runtime(),
                }
            }),
        }) {
            print_and_flush_stdout(stdout, &end);
        }

        // Every diagnostic has been emitted, including the failure itself.
        if type_aware_failed {
            return CliRunResult::TsGoLintError;
        }

        // When --suppress-all is used and the file was written successfully,
        // exit with success (matching ESLint behavior: suppressing is a success action).
        if suppress_all_succeeded {
            return CliRunResult::LintSucceeded;
        }

        if has_unpruned_suppressions {
            return CliRunResult::LintUnprunedSuppressions;
        }

        if diagnostic_result.errors_count() > 0 {
            CliRunResult::LintFoundErrors
        } else if deny_warnings && diagnostic_result.warnings_count() > 0 {
            CliRunResult::LintNoWarningsAllowed
        } else if diagnostic_result.max_warnings_exceeded() {
            CliRunResult::LintMaxWarningsExceeded
        } else {
            CliRunResult::LintSucceeded
        }
    }
}

impl CliRunner {
    #[must_use]
    pub fn with_cwd(mut self, cwd: PathBuf) -> Self {
        self.cwd = cwd;
        self
    }

    #[cfg(feature = "napi")]
    #[must_use]
    pub fn with_config_loader(mut self, config_loader: Option<JsConfigLoaderCb>) -> Self {
        self.js_config_loader = config_loader;
        self
    }

    fn get_diagnostic_service(
        reporter: &OutputFormatter,
        warning_options: &WarningOptions,
        misc_options: &MiscOptions,
        max_warnings: Option<usize>,
    ) -> (DiagnosticService, DiagnosticSender) {
        let (service, sender) = DiagnosticService::new(reporter.get_diagnostic_reporter());
        (
            service
                .with_quiet(warning_options.quiet)
                .with_silent(misc_options.silent)
                .with_max_warnings(max_warnings),
            sender,
        )
    }

    fn handle_no_files_found(
        stdout: &mut dyn Write,
        output_formatter: &OutputFormatter,
        now: Instant,
        number_of_rules: Option<usize>,
        no_error_on_unmatched_pattern: bool,
    ) -> CliRunResult {
        if !no_error_on_unmatched_pattern {
            print_and_flush_stdout(
                stdout,
                "No files found to lint. Please check your paths and ignore patterns.\n",
            );
        }

        if let Some(end) = output_formatter.lint_command_info(&LintCommandInfo {
            number_of_files: 0,
            number_of_rules,
            threads_count: rayon::current_num_threads(),
            start_time: now.elapsed(),
            oxlint_suppression_file_action: OxlintSuppressionFileAction::None,
            rule_timings: None,
        }) {
            print_and_flush_stdout(stdout, &end);
        }

        if no_error_on_unmatched_pattern {
            CliRunResult::LintSucceeded
        } else {
            CliRunResult::LintNoFilesFound
        }
    }

    // moved into a separate function for readability, but it's only ever used
    // in one place.
    fn get_filters(
        filters_arg: Vec<(AllowWarnDeny, String)>,
    ) -> Result<Vec<LintFilter>, (CliRunResult, String)> {
        let mut filters = Vec::with_capacity(filters_arg.len());

        for (severity, filter_arg) in filters_arg {
            match LintFilter::new(severity, filter_arg) {
                Ok(filter) => {
                    filters.push(filter);
                }
                Err(InvalidFilterKind::Empty) => {
                    return Err((
                        CliRunResult::InvalidOptionSeverityWithoutFilter,
                        format!("Cannot {severity} an empty filter.\n"),
                    ));
                }
                Err(InvalidFilterKind::PluginMissing(filter)) => {
                    return Err((
                        CliRunResult::InvalidOptionSeverityWithoutPluginName,
                        format!(
                            "Failed to {severity} filter {filter}: Plugin name is missing. Expected <plugin>/<rule>\n"
                        ),
                    ));
                }
                Err(InvalidFilterKind::RuleMissing(filter)) => {
                    return Err((
                        CliRunResult::InvalidOptionSeverityWithoutRuleName,
                        format!(
                            "Failed to {severity} filter {filter}: Rule name is missing. Expected <plugin>/<rule>\n"
                        ),
                    ));
                }
            }
        }

        Ok(filters)
    }
}

/// The error when configs, and no flag, ask for type checking without type-aware linting.
///
/// A nested config may be far from the working directory, so the configs are named, unless none
/// of them has a file.
fn type_check_without_type_aware_message(config_paths: &[Option<&Path>], cwd: &Path) -> String {
    if config_paths.iter().all(Option::is_none) {
        return "The `options.typeCheck` option requires type-aware linting.\nEnable `options.typeAware` in your config, or pass `--type-aware`.\n".to_string();
    }
    let configs = config_paths
        .iter()
        .map(|path| {
            path.map_or_else(
                || "a config without a file".to_string(),
                |path| config_display_path(path, Some(cwd)),
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "The `options.typeCheck` option requires type-aware linting, but no config enables `options.typeAware`.\n`options.typeCheck` is set in: {configs}\nEnable `options.typeAware` in those configs, or pass `--type-aware`.\n"
    )
}

pub fn print_and_flush_stdout(stdout: &mut dyn Write, message: &str) {
    write_and_flush(stdout, message.as_bytes());
}

pub fn print_and_flush_stderr(stderr: &mut dyn Write, message: &str) {
    write_and_flush(stderr, message.as_bytes());
}

fn write_and_flush(out: &mut dyn Write, bytes: &[u8]) {
    out.write_all(bytes).or_else(check_for_writer_error).unwrap();
    out.flush().or_else(check_for_writer_error).unwrap();
}

fn check_for_writer_error(error: std::io::Error) -> Result<(), std::io::Error> {
    // Do not panic when the process is killed (e.g. piping into `less`).
    if matches!(
        error.kind(),
        ErrorKind::Interrupted | ErrorKind::BrokenPipe | ErrorKind::WouldBlock
    ) {
        Ok(())
    } else {
        Err(error)
    }
}

fn render_report(handler: &GraphicalReportHandler, diagnostic: &OxcDiagnostic) -> String {
    let mut err = String::new();
    handler.render_report(&mut err, diagnostic).unwrap();
    err
}

fn render_config_builder_error(
    handler: &GraphicalReportHandler,
    error: ConfigBuilderError,
) -> String {
    match error {
        ConfigBuilderError::RuleConfigurationErrors { errors } => errors
            .iter()
            .map(|e| render_report(handler, &OxcDiagnostic::error(e.to_string())))
            .collect::<String>(),
        _ => render_report(handler, &OxcDiagnostic::error(error.to_string())),
    }
}

#[cfg(test)]
mod test {
    use std::{fs, process::Termination};

    use crate::{DEFAULT_OXLINTRC_NAME, cli::CliRunResult, tester::Tester};
    use oxc_linter::rules::RULES;

    fn markdown_rule_row<'a>(output: &'a str, plugin: &str, name: &str) -> Vec<&'a str> {
        output
            .lines()
            .find_map(|line| {
                let cells = line.split('|').skip(1).take(5).map(str::trim).collect::<Vec<_>>();
                (cells.len() == 5 && cells[0] == name && cells[1] == plugin).then_some(cells)
            })
            .unwrap_or_else(|| panic!("Missing rule row for {plugin}/{name}"))
    }

    // lints the full directory of fixtures,
    // so do not snapshot it, test only
    #[test]
    fn no_arg() {
        let args = &[];
        Tester::new().test(args);
    }

    #[test]
    fn dir() {
        let args = &["fixtures/cli/linter"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn cwd() {
        let args = &["debugger.js"];
        Tester::new().with_cwd("fixtures/cli/linter".into()).test_and_snapshot(args);
    }

    #[test]
    fn file() {
        let args = &["fixtures/cli/linter/debugger.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn multi_files() {
        let args = &["fixtures/cli/linter/debugger.js", "fixtures/cli/linter/nan.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn wrong_extension() {
        let args = &["foo.asdf"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn wrong_extension_with_no_error_on_unmatched_pattern() {
        let args = &["--no-error-on-unmatched-pattern", "foo.asdf"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn ignore_pattern() {
        let args =
            &["--ignore-pattern", "**/*.js", "--ignore-pattern", "**/*.vue", "fixtures/cli/linter"];
        Tester::new().test_and_snapshot(args);
    }

    /// When a file is explicitly passed as a path and `--no-ignore`
    /// is not present, the ignore file should take precedence.
    /// See https://github.com/oxc-project/oxc/issues/1124
    #[test]
    fn ignore_file_overrides_explicit_args() {
        let args =
            &["--ignore-path", "fixtures/cli/linter/.customignore", "fixtures/cli/linter/nan.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn ignore_file_overrides_explicit_args_with_no_error_on_unmatched_pattern() {
        let args = &[
            "--no-error-on-unmatched-pattern",
            "--ignore-path",
            "fixtures/cli/linter/.customignore",
            "fixtures/cli/linter/nan.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn ignore_file_no_ignore() {
        let args = &[
            "--ignore-path",
            "fixtures/cli/linter/.customignore",
            "--no-ignore",
            "fixtures/cli/linter/nan.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    // https://github.com/oxc-project/oxc/issues/25107
    fn gitignored_walk_root() {
        use crate::cli::CliRunResult;

        let temp_dir = tempfile::tempdir().unwrap();
        let repo_path = temp_dir.path().join("repo");
        let pkg_path = repo_path.join("sub").join("generated").join("pkg");
        fs::create_dir_all(&pkg_path).unwrap();
        fs::create_dir(repo_path.join(".git")).unwrap();
        fs::write(repo_path.join("sub").join(".gitignore"), "generated\n").unwrap();
        fs::write(pkg_path.join("index.ts"), "debugger;\n").unwrap();

        let run = |args: &[&str]| Tester::new().with_cwd(pkg_path.clone()).test_output(args);

        // Running from inside the ignored tree finds nothing.
        let (_, result) = run(&[]);
        assert!(matches!(result, CliRunResult::LintNoFilesFound), "{result:?}");

        // Explicitly passed gitignored directories are skipped too.
        let (_, result) = Tester::new().with_cwd(repo_path).test_output(&["sub/generated/pkg"]);
        assert!(matches!(result, CliRunResult::LintNoFilesFound), "{result:?}");

        // But an explicitly named file is linted even when gitignored;
        // `.gitignore` only scopes discovery.
        let (stdout, result) = run(&["-D", "no-debugger", "index.ts"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
        assert!(stdout.contains("on 1 file"), "{stdout}");

        // `--no-ignore=cli` (the historical bare behavior) keeps git's sources active for the walk.
        let (_, result) = run(&["--no-ignore=cli"]);
        assert!(matches!(result, CliRunResult::LintNoFilesFound), "{result:?}");

        // `--no-ignore=vcs` disables the gitignore layer for the walk as well;
        // bare `--no-ignore` now disables every ignore source.
        // https://github.com/oxc-project/oxc/issues/25259
        let (stdout, result) = run(&["-D", "no-debugger", "--no-ignore=vcs"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
        let (stdout, result) = run(&["-D", "no-debugger", "--no-ignore"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
        let (stdout, result) = run(&["-D", "no-debugger", "--no-ignore=all"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
    }

    #[test]
    fn no_ignore_config_disables_config_ignore_patterns() {
        use crate::cli::CliRunResult;

        let temp_dir = tempfile::tempdir().unwrap();
        let root = temp_dir.path();
        fs::write(root.join(".oxlintrc.json"), r#"{ "ignorePatterns": ["ignored"] }"#).unwrap();
        fs::create_dir(root.join("ignored")).unwrap();
        fs::write(root.join("ignored").join("index.js"), "debugger;\n").unwrap();

        let run = |args: &[&str]| Tester::new().with_cwd(root.to_path_buf()).test_output(args);

        let (_, result) = run(&["-D", "no-debugger", "ignored/index.js"]);
        assert!(!matches!(result, CliRunResult::LintFoundErrors), "{result:?}");

        let (stdout, result) =
            run(&["-D", "no-debugger", "--no-ignore=config", "ignored/index.js"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
    }

    #[cfg(unix)]
    #[test]
    fn gitignore_directory_pattern_does_not_filter_explicit_symlink() {
        use std::os::unix::fs::symlink;

        use crate::cli::CliRunResult;

        let temp_dir = tempfile::tempdir().unwrap();
        let repo_path = temp_dir.path().join("repo");
        let target = repo_path.join("target");

        fs::create_dir_all(repo_path.join(".git")).unwrap();
        fs::create_dir(&target).unwrap();
        fs::write(target.join("index.js"), "debugger;\n").unwrap();
        fs::write(repo_path.join(".gitignore"), "link/\n").unwrap();
        symlink("target", repo_path.join("link")).unwrap();

        let (stdout, result) =
            Tester::new().with_cwd(repo_path).test_output(&["-D", "no-debugger", "link"]);
        assert!(matches!(result, CliRunResult::LintFoundErrors), "{result:?}\n{stdout}");
        assert!(stdout.contains("on 1 file"), "{stdout}");
    }

    #[test]
    fn ignore_flow() {
        let args = &["--import-plugin", "fixtures/cli/flow/index.mjs"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    // https://github.com/oxc-project/oxc/issues/7406
    fn ignore_flow_import_plugin_directory() {
        let args = &["--import-plugin", "-A all", "-D no-cycle", "fixtures/cli/flow/"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    // https://github.com/oxc-project/oxc/issues/9023
    fn ignore_file_current_dir() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_file_current_dir".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    // https://github.com/oxc-project/oxc/issues/13204
    fn ignore_pattern_non_glob_syntax() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_pattern_non_glob_syntax".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    fn ignore_patterns_empty_nested() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_empty_nested".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    fn ignore_patterns_relative() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_relative".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    // https://github.com/oxc-project/oxc/issues/24310
    fn ignore_patterns_ancestor_config() {
        // Config is found via ancestor search; its `ignorePatterns` should be
        // rooted at the config file's directory, not CWD.
        let args = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_ancestor_config/packages/foo".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn ignore_patterns_config_path_with_parent_references() {
        // `..` components in a `--config` path must be normalized before the config's
        // directory is used as the root for `ignorePatterns`, otherwise the patterns
        // silently never match.
        let args = &["-c", "./packages/../.oxlintrc.json", "."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_ancestor_config".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn ignore_patterns_with_symlink() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_symlink".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    fn ignore_patterns_whitelist() {
        let args1 = &[];
        let args2 = &["."];
        Tester::new()
            .with_cwd("fixtures/cli/ignore_patterns_whitelist".into())
            .test_and_snapshot_multiple(&[args1, args2]);
    }

    #[test]
    fn filter_allow_all() {
        let args = &["-A", "all", "fixtures/cli/linter"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn filter_allow_one() {
        let args = &["-W", "correctness", "-A", "no-debugger", "fixtures/cli/linter/debugger.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn filter_error() {
        let args = &["-D", "correctness", "fixtures/cli/linter/debugger.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn eslintrc_error() {
        let args = &["-c", "fixtures/cli/linter/eslintrc.json", "fixtures/cli/linter/debugger.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn eslintrc_off() {
        let args =
            &["-c", "fixtures/cli/eslintrc_off/eslintrc.json", "fixtures/cli/eslintrc_off/test.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn oxlint_config_auto_detection() {
        let args = &["debugger.js"];
        Tester::new().with_cwd("fixtures/cli/auto_config_detection".into()).test_and_snapshot(args);
    }

    #[test]
    fn oxlint_config_auto_detection_jsonc() {
        let args = &["debugger.js"];
        Tester::new()
            .with_cwd("fixtures/cli/auto_config_detection_jsonc".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_os = "windows"))] // Skipped on Windows due to snapshot diffs from path separators (`/` vs `\`)
    fn oxlint_config_auto_detection_parse_error() {
        let args = &["debugger.js"];
        Tester::new()
            .with_cwd("fixtures/cli/auto_config_parse_error".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn eslintrc_no_undef() {
        let args = &[
            "-W",
            "no-undef",
            "-c",
            "fixtures/cli/no_undef/eslintrc.json",
            "fixtures/cli/no_undef/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn eslintrc_no_env() {
        let args = &[
            "-W",
            "no-undef",
            "-c",
            "fixtures/cli/eslintrc_env/eslintrc_no_env.json",
            "fixtures/cli/eslintrc_env/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn eslintrc_with_env() {
        let args = &[
            "-c",
            "fixtures/cli/eslintrc_env/eslintrc_env_browser.json",
            "fixtures/cli/eslintrc_env/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn no_empty_allow_empty_catch() {
        let args = &[
            "-c",
            "fixtures/cli/no_empty_allow_empty_catch/eslintrc.json",
            "-W",
            "no-empty",
            "fixtures/cli/no_empty_allow_empty_catch/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn no_empty_disallow_empty_catch() {
        let args = &[
            "-c",
            "fixtures/cli/no_empty_disallow_empty_catch/eslintrc.json",
            "-W",
            "no-empty",
            "fixtures/cli/no_empty_disallow_empty_catch/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn no_console_off() {
        let args = &[
            "-c",
            "fixtures/cli/no_console_off/eslintrc.json",
            "fixtures/cli/no_console_off/test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn typescript_eslint() {
        let args = &[
            "-c",
            "fixtures/cli/typescript_eslint/eslintrc.json",
            "fixtures/cli/typescript_eslint/test.ts",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn typescript_eslint_off() {
        let args = &[
            "-c",
            "fixtures/cli/typescript_eslint/eslintrc.json",
            "--disable-typescript-plugin",
            "fixtures/cli/typescript_eslint/test.ts",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn js_and_jsx() {
        let args = &["fixtures/cli/linter/js_as_jsx.js"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn debug_timings() {
        Tester::new().test_and_snapshot(&[
            "--debug",
            "timings",
            "--threads",
            "1",
            "-A",
            "all",
            "-W",
            "no-debugger",
            "fixtures/cli/linter/debugger.js",
        ]);
    }

    #[test]
    fn debug_files() {
        Tester::new().test_and_snapshot(&["--debug", "files", "fixtures/cli/linter"]);
    }

    #[test]
    fn lint_vue_file() {
        let args = &["fixtures/cli/vue/debugger.vue"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn lint_empty_vue_file() {
        let args = &["fixtures/cli/vue/empty.vue"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn lint_invalid_vue_file() {
        let args = &["fixtures/cli/vue/invalid.vue"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn lint_astro_file() {
        let args = &["fixtures/cli/astro/debugger.astro"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn lint_svelte_file() {
        let args = &["fixtures/cli/svelte/debugger.svelte"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn lint_svelte_module_and_instance_scripts() {
        let output =
            Tester::new().test_output_verbose(&["fixtures/cli/svelte/module-script.svelte"]);

        assert_eq!(output.matches("eslint(no-debugger)").count(), 2);
        assert!(output.contains("fixtures/cli/svelte/module-script.svelte:2:2"));
        assert!(output.contains("fixtures/cli/svelte/module-script.svelte:6:2"));
    }

    #[test]
    fn lint_svelte_context_module_and_instance_scripts() {
        let output = Tester::new()
            .test_output_verbose(&["fixtures/cli/svelte/context-module-script.svelte"]);

        assert_eq!(output.matches("eslint(no-debugger)").count(), 2);
        assert!(output.contains("fixtures/cli/svelte/context-module-script.svelte:2:2"));
        assert!(output.contains("fixtures/cli/svelte/context-module-script.svelte:6:2"));
    }

    #[test]
    fn lint_svelte_context_module_and_typescript_scripts() {
        let output = Tester::new()
            .test_output_verbose(&["fixtures/cli/svelte/context-module-script-ts.svelte"]);

        assert_eq!(output.matches("eslint(no-debugger)").count(), 2);
        assert!(output.contains("fixtures/cli/svelte/context-module-script-ts.svelte:2:2"));
        assert!(output.contains("fixtures/cli/svelte/context-module-script-ts.svelte:7:2"));
    }

    #[test]
    fn test_tsconfig_option() {
        // passed
        Tester::new()
            .with_cwd("fixtures/cli/tsconfig".into())
            .test(&["--tsconfig", "tsconfig.json"]);

        // failed
        Tester::new()
            .with_cwd("fixtures/cli/tsconfig".into())
            .test_and_snapshot(&["--tsconfig", "non-exists.json"]);
    }

    #[test]
    fn test_enable_vitest_rule_without_plugin() {
        let args = &[
            "-c",
            "fixtures/cli/eslintrc_vitest_replace/eslintrc.json",
            "fixtures/cli/eslintrc_vitest_replace/foo.test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_enable_vitest_plugin() {
        let args = &[
            "--vitest-plugin",
            "-c",
            "fixtures/cli/eslintrc_vitest_replace/eslintrc.json",
            "fixtures/cli/eslintrc_vitest_replace/foo.test.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_vitest_typecheck_test_d_files() {
        let args = &[
            "-c",
            "fixtures/cli/vitest_typecheck_files/.oxlintrc.json",
            "fixtures/cli/vitest_typecheck_files/types.test-d.ts",
            "fixtures/cli/vitest_typecheck_files/types.spec-d.ts",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_import_plugin_enabled_in_config() {
        let args_1 = &["-c", ".oxlintrc.json", "test.js"];
        // support import-x namespace see #8779
        let args_2 = &["-c", ".oxlintrc-import-x.json", "test.js"];
        Tester::new()
            .with_cwd("fixtures/cli/import".into())
            .test_and_snapshot_multiple(&[args_1, args_2]);
    }

    #[test]
    fn test_fix_no_new_wrappers() {
        let tester = Tester::new().with_cwd("fixtures/cli/fix_argument".into());
        for (file, before, after) in [
            ("fix.js", "var x = new String('Hello world');\n", "var x = 'Hello world';\n"),
            (
                "fix.vue",
                "<script>var x = new String('Hello world');</script>\n<script>var y = new String('Hello world');</script>\n",
                "<script>var x = 'Hello world';</script>\n<script>var y = 'Hello world';</script>\n",
            ),
        ] {
            tester.test_fix(file, before, before);
            tester.test_fix_with_args(file, before, after, &["--fix-suggestions"]);
        }
    }

    #[test]
    fn test_fix_skip_suggestion() {
        let tester = Tester::new().with_cwd("fixtures/cli/fix_argument".into());
        let test_1 = "debugger\n";
        tester.test_fix("skip_suggestion.js", test_1, test_1);
        let test_2 = "<script>debugger;</script>\n<script>debugger;</script>\n";
        tester.test_fix("skip_suggestion.vue", test_2, test_2);
    }

    #[test]
    fn test_duplicate_type_import_fixes() {
        let tester = Tester::new().with_cwd("fixtures/cli/type_import_fixes".into());
        let split = "import { bar } from 'pkg';\nimport type { Foo } from 'pkg';\n";
        tester.test_fix("duplicate.ts", split, split);
        let merged = "import { bar,type Foo } from 'pkg';\n";
        tester.test_fix("compatible.ts", split, merged);
        let disable = "/* oxlint-disable import/consistent-type-specifier-style */\n\n";
        tester.test_fix("disabled.ts", &format!("{disable}{split}"), &format!("{disable}{merged}"));
    }

    #[test]
    fn test_fix_unused_disable_directives_inline() {
        Tester::new().with_cwd("fixtures/cli/fix_argument".into()).test_fix_with_args(
            "unused_disable_directives_inline.vue",
            "<script>\nfunction f() { return/* oxlint-disable no-debugger */42; }\nfunction g() { return /* oxlint-disable no-console\n*/ 42; }\nconst/* oxlint-disable no-alert */x = 1;\n</script>\n",
            "<script>\nfunction f() { return 42; }\nfunction g() { return \n 42; }\nconst x = 1;\n</script>\n",
            &["--report-unused-disable-directives"],
        );
    }

    #[test]
    fn test_fix_unused_disable_directives_paired() {
        Tester::new().with_cwd("fixtures/cli/fix_argument".into()).test_fix_with_args(
            "unused_disable_directives_paired.vue",
            "<script>\n/* oxlint-disable */\nconst a = 1;\n/* oxlint-enable */\ndebugger;\n/* oxlint-disable no-debugger, no-console */\ndebugger;\n/* oxlint-enable no-debugger, no-console */\nconsole.log(1);\n</script>\n",
            "<script>\nconst a = 1;\n/* oxlint-enable */\ndebugger;\n/* oxlint-disable no-debugger */\ndebugger;\n/* oxlint-enable no-debugger, no-console */\nconsole.log(1);\n</script>\n",
            &["--report-unused-disable-directives", "-D", "no-console"],
        );
    }

    #[test]
    fn test_fix_unused_disable_directives() {
        let tester = Tester::new().with_cwd("fixtures/cli/fix_argument".into());
        let fix = &["--report-unused-disable-directives"];
        let fix_suggestions = &["--report-unused-disable-directives", "--fix-suggestions"];

        // `eslint-disable` directives may still be needed by ESLint, so only `oxlint-disable`
        // directives are removed without `--fix-suggestions`.
        let js = "// oxlint-disable-next-line no-debugger\nconst a = 1;\n// eslint-disable-next-line no-debugger\nconst b = 2;\n// oxlint-disable-next-line no-debugger, no-console\ndebugger;\n";
        tester.test_fix_with_args(
            "unused_disable_directives.js",
            js,
            "const a = 1;\n// eslint-disable-next-line no-debugger\nconst b = 2;\n// oxlint-disable-next-line no-debugger\ndebugger;\n",
            fix,
        );
        tester.test_fix_with_args(
            "unused_disable_directives.js",
            js,
            "const a = 1;\nconst b = 2;\n// oxlint-disable-next-line no-debugger\ndebugger;\n",
            fix_suggestions,
        );

        let vue = "<script>\n// oxlint-disable-next-line no-debugger\nconst a = 1;\n// eslint-disable-next-line no-debugger\nconst b = 2;\n</script>\n";
        tester.test_fix_with_args(
            "unused_disable_directives.vue",
            vue,
            "<script>\nconst a = 1;\n// eslint-disable-next-line no-debugger\nconst b = 2;\n</script>\n",
            fix,
        );
        tester.test_fix_with_args(
            "unused_disable_directives.vue",
            vue,
            "<script>\nconst a = 1;\nconst b = 2;\n</script>\n",
            fix_suggestions,
        );

        // Directive spans are stale once other fixes rewrite the file, so the directive is
        // only removed by the next run.
        tester.test_fix_with_args(
            "unused_disable_directives_with_fix.js",
            "// oxlint-disable-next-line no-debugger\nvar x = new String('Hello world');\n",
            "// oxlint-disable-next-line no-debugger\nvar x = 'Hello world';\n",
            fix_suggestions,
        );
    }

    #[test]
    fn test_print_config_ban_all_rules() {
        let args = &["-A", "all", "--print-config"];
        Tester::new().with_cwd("fixtures".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_print_config_ban_rules() {
        let args = &[
            "-c",
            "fixtures/cli/print_config/ban_rules/eslintrc.json",
            "-A",
            "all",
            "-D",
            "eqeqeq",
            "--print-config",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_print_config_cli_option_precedence() {
        let temp_dir = tempfile::tempdir().unwrap();
        let options = serde_json::json!({
            "typeAware": false,
            "typeCheck": false,
            "denyWarnings": false,
            "maxWarnings": 5,
            "reportUnusedDisableDirectives": "deny",
            "respectEslintDisableDirectives": false
        });
        fs::write(
            temp_dir.path().join("base.json"),
            serde_json::to_string(&serde_json::json!({ "options": options })).unwrap(),
        )
        .unwrap();
        fs::write(temp_dir.path().join(DEFAULT_OXLINTRC_NAME), r#"{ "extends": ["./base.json"] }"#)
            .unwrap();
        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let cases: &[(&[&str], serde_json::Value)] = &[
            (&[], serde_json::json!({})),
            (
                &[
                    "--type-aware",
                    "--type-check",
                    "--deny-warnings",
                    "--max-warnings",
                    "0",
                    "--report-unused-disable-directives-severity",
                    "off",
                ],
                serde_json::json!({
                    "typeAware": true,
                    "typeCheck": true,
                    "denyWarnings": true,
                    "maxWarnings": 0,
                    "reportUnusedDisableDirectives": "allow"
                }),
            ),
            (
                &["--report-unused-disable-directives"],
                serde_json::json!({ "reportUnusedDisableDirectives": "warn" }),
            ),
            (
                &["--report-unused-disable-directives-severity", "warn"],
                serde_json::json!({ "reportUnusedDisableDirectives": "warn" }),
            ),
            (
                &["--type-check-only", "--report-unused-disable-directives"],
                serde_json::json!({
                    "typeAware": true,
                    "typeCheck": true,
                    "reportUnusedDisableDirectives": "allow"
                }),
            ),
        ];
        for (flags, overrides) in cases {
            let mut args = vec!["--print-config"];
            args.extend_from_slice(flags);
            let (output, result) = tester.test_output(&args);
            assert!(matches!(result, CliRunResult::PrintConfigResult), "{args:?}: {output}");
            let printed: serde_json::Value = serde_json::from_str(&output).unwrap();
            let mut expected = options.clone();
            expected.as_object_mut().unwrap().extend(overrides.as_object().unwrap().clone());
            assert_eq!(printed["options"], expected, "{args:?}");
        }
    }

    #[test]
    fn test_print_config_custom_settings() {
        let temp_dir = tempfile::tempdir().unwrap();
        let settings = serde_json::json!({
            "custom": { "values": [null, true, 42, "value"] },
            "react": { "custom": { "enabled": true } },
            "jest": { "version": "20.1.23" }
        });
        fs::write(
            temp_dir.path().join(DEFAULT_OXLINTRC_NAME),
            serde_json::to_string(&serde_json::json!({ "settings": settings })).unwrap(),
        )
        .unwrap();
        let (output, result) =
            Tester::new().with_cwd(temp_dir.path().to_path_buf()).test_output(&["--print-config"]);
        assert!(matches!(result, CliRunResult::PrintConfigResult));
        let printed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(printed["settings"]["custom"], settings["custom"]);
        assert_eq!(printed["settings"]["react"]["custom"], settings["react"]["custom"]);
        assert_eq!(printed["settings"]["react"]["formComponents"], serde_json::json!([]));
        assert_eq!(printed["settings"]["jest"]["version"], 20);
    }

    #[test]
    fn test_print_config_validates_option_combinations() {
        let temp_dir = tempfile::tempdir().unwrap();
        fs::write(temp_dir.path().join("test.ts"), "").unwrap();
        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let cases: &[&[&str]] = &[
            &["--type-check"],
            &["--type-check-only", "--fix"],
            &["--type-check-only", "--fix-suggestions"],
            &["--type-check-only", "--fix-dangerously"],
            &["--type-check-only", "--suppress-all"],
            &["--type-check-only", "--prune-suppressions"],
            &["--type-check-only", "--fix", "--suppress-all"],
        ];
        let modes: &[&[&str]] = &[&[], &["--rules"], &["--debug", "files"]];
        for flags in cases {
            let mut args = vec!["test.ts"];
            args.extend_from_slice(flags);
            let (lint_output, lint_result) = tester.test_output(&args);
            assert!(matches!(
                lint_result,
                CliRunResult::InvalidOptionTypeCheckWithoutTypeAware
                    | CliRunResult::InvalidOptionTypeCheckOnlyWithFix
                    | CliRunResult::InvalidOptionTypeCheckOnlyWithSuppressionUpdate
            ));

            args.push("--print-config");
            for mode in modes {
                let mut print_args = args.clone();
                print_args.extend_from_slice(mode);
                let (print_output, print_result) = tester.test_output(&print_args);
                assert_eq!(
                    std::mem::discriminant(&print_result),
                    std::mem::discriminant(&lint_result),
                    "{print_args:?}"
                );
                assert_eq!(print_output, lint_output, "{print_args:?}");
            }
        }
    }

    #[test]
    fn test_print_config_validates_inherited_type_check_options() {
        let temp_dir = tempfile::tempdir().unwrap();
        fs::write(temp_dir.path().join("test.ts"), "").unwrap();
        fs::write(
            temp_dir.path().join("base.json"),
            r#"{ "options": { "typeCheck": true, "typeAware": false } }"#,
        )
        .unwrap();
        fs::write(temp_dir.path().join(DEFAULT_OXLINTRC_NAME), r#"{ "extends": ["./base.json"] }"#)
            .unwrap();
        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let (lint_output, lint_result) = tester.test_output(&["test.ts"]);
        let (print_output, print_result) = tester.test_output(&["--print-config"]);
        assert!(matches!(lint_result, CliRunResult::InvalidOptionTypeCheckWithoutTypeAware));
        assert!(matches!(print_result, CliRunResult::InvalidOptionTypeCheckWithoutTypeAware));
        assert_eq!(print_output, lint_output);

        let (output, result) = tester.test_output(&["--print-config", "--type-aware"]);
        assert!(matches!(result, CliRunResult::PrintConfigResult));
        let printed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(printed["options"]["typeAware"], true);
        assert_eq!(printed["options"]["typeCheck"], true);
    }

    #[test]
    fn test_inspection_modes_skip_lint_option_validation() {
        let temp_dir = tempfile::tempdir().unwrap();
        fs::write(temp_dir.path().join("test.ts"), "").unwrap();
        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let (_, result) = tester.test_output(&["--rules", "--type-check"]);
        assert!(matches!(result, CliRunResult::None));
        let (output, result) = tester.test_output(&["--debug", "files", "--type-check", "test.ts"]);
        assert!(matches!(result, CliRunResult::LintSucceeded));
        assert_eq!(output, "test.ts\n");
    }

    #[test]
    fn test_print_config_validates_overrides() {
        let temp_dir = tempfile::tempdir().unwrap();
        fs::write(temp_dir.path().join("test.ts"), "").unwrap();
        fs::write(
            temp_dir.path().join(DEFAULT_OXLINTRC_NAME),
            r#"{
                "overrides": [{
                    "files": ["*.ts"],
                    "rules": { "not-a-real-rule": "error" }
                }]
            }"#,
        )
        .unwrap();
        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let (lint_output, lint_result) = tester.test_output(&["test.ts"]);
        let (print_output, print_result) = tester.test_output(&["--print-config"]);

        assert!(matches!(lint_result, CliRunResult::InvalidOptionConfig));
        assert!(matches!(print_result, CliRunResult::InvalidOptionConfig));
        assert!(print_output.contains("Failed to build configuration."));
        assert!(print_output.contains("not-a-real-rule"));
        assert_eq!(print_output, lint_output);
    }

    #[test]
    fn test_init_config() {
        let temp_dir = tempfile::tempdir().expect("Could not create a temp dir");
        let config_path = temp_dir.path().join(DEFAULT_OXLINTRC_NAME);
        assert!(!fs::exists(&config_path).unwrap());

        let tester = Tester::new().with_cwd(temp_dir.path().to_path_buf());
        let (output, stderr, result) = tester.test_output_with_stderr(&["--init"]);
        assert_eq!(output, "Configuration file created\n");
        assert_eq!(stderr, "");
        assert!(matches!(result, CliRunResult::ConfigFileInitSucceeded));
        assert_eq!(result.report(), std::process::ExitCode::SUCCESS);

        assert!(fs::exists(&config_path).unwrap());

        let content = fs::read_to_string(&config_path).unwrap();

        insta::assert_snapshot!("init_config", content);

        assert_init_config_already_exists(&tester);
        assert_eq!(fs::read_to_string(config_path).unwrap(), content);
    }

    fn assert_init_config_already_exists(tester: &Tester) {
        let (stdout, stderr, result) = tester.test_output_with_stderr(&["--init"]);
        assert_eq!(stdout, "");
        assert_eq!(stderr, "Oxlint config file already exists.\nRemove it and re-run.\n");
        assert!(matches!(result, CliRunResult::ConfigFileInitFailed));
        assert_eq!(result.report(), std::process::ExitCode::FAILURE);
    }

    #[test]
    fn test_init_config_existing_file() {
        for (name, content) in [
            (".oxlintrc.json", r#"{"rules":{"eqeqeq":"error"}}"#),
            (".oxlintrc.json", "invalid JSON"),
            (".oxlintrc.jsonc", "// custom config\n{}"),
            ("oxlint.config.ts", "export default { rules: { eqeqeq: 'error' } };"),
            ("oxlint.config.mts", "export default { rules: { eqeqeq: 'error' } };"),
        ] {
            let temp_dir = tempfile::tempdir().unwrap();
            let config_path = temp_dir.path().join(name);
            fs::write(&config_path, content).unwrap();

            assert_init_config_already_exists(
                &Tester::new().with_cwd(temp_dir.path().to_path_buf()),
            );

            assert_eq!(fs::read_to_string(config_path).unwrap(), content);
            assert_eq!(fs::read_dir(temp_dir.path()).unwrap().count(), 1);
        }
    }

    #[test]
    fn test_init_config_multiple_existing_files() {
        let temp_dir = tempfile::tempdir().unwrap();
        let configs = [
            (".oxlintrc.jsonc", "// custom config\n{}"),
            ("oxlint.config.ts", "export default {};"),
        ];
        for (name, content) in configs {
            fs::write(temp_dir.path().join(name), content).unwrap();
        }

        assert_init_config_already_exists(&Tester::new().with_cwd(temp_dir.path().to_path_buf()));

        for (name, content) in configs {
            assert_eq!(fs::read_to_string(temp_dir.path().join(name)).unwrap(), content);
        }
        assert_eq!(fs::read_dir(temp_dir.path()).unwrap().count(), configs.len());
    }

    #[test]
    fn test_init_config_existing_directory() {
        for name in [".oxlintrc.json", ".oxlintrc.jsonc", "oxlint.config.ts", "oxlint.config.mts"] {
            let temp_dir = tempfile::tempdir().unwrap();
            let config_path = temp_dir.path().join(name);
            fs::create_dir(&config_path).unwrap();

            assert_init_config_already_exists(
                &Tester::new().with_cwd(temp_dir.path().to_path_buf()),
            );

            assert!(config_path.is_dir());
            assert_eq!(fs::read_dir(&config_path).unwrap().count(), 0);
            assert_eq!(fs::read_dir(temp_dir.path()).unwrap().count(), 1);
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_init_config_existing_symlink() {
        for name in [".oxlintrc.json", ".oxlintrc.jsonc", "oxlint.config.ts", "oxlint.config.mts"] {
            for dangling in [false, true] {
                let temp_dir = tempfile::tempdir().unwrap();
                let config_path = temp_dir.path().join(name);
                let target = temp_dir.path().join("target");
                let content = r#"{"rules":{"eqeqeq":"error"}}"#;
                if !dangling {
                    fs::write(&target, content).unwrap();
                }
                std::os::unix::fs::symlink(&target, &config_path).unwrap();

                assert_init_config_already_exists(
                    &Tester::new().with_cwd(temp_dir.path().to_path_buf()),
                );

                assert_eq!(fs::read_link(&config_path).unwrap(), target);
                if dangling {
                    assert!(!target.exists());
                } else {
                    assert_eq!(fs::read_to_string(target).unwrap(), content);
                }
                assert_eq!(
                    fs::read_dir(temp_dir.path()).unwrap().count(),
                    if dangling { 1 } else { 2 }
                );
            }
        }
    }

    #[test]
    fn test_init_config_in_child_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let parent_config_path = temp_dir.path().join(DEFAULT_OXLINTRC_NAME);
        let content = r#"{"rules":{"eqeqeq":"error"}}"#;
        fs::write(&parent_config_path, content).unwrap();
        let child_dir = temp_dir.path().join("child");
        fs::create_dir(&child_dir).unwrap();

        let (output, stderr, result) =
            Tester::new().with_cwd(child_dir.clone()).test_output_with_stderr(&["--init"]);

        assert_eq!(output, "Configuration file created\n");
        assert_eq!(stderr, "");
        assert!(matches!(result, CliRunResult::ConfigFileInitSucceeded));
        assert!(child_dir.join(DEFAULT_OXLINTRC_NAME).is_file());
        assert_eq!(fs::read_to_string(parent_config_path).unwrap(), content);
    }

    #[test]
    fn test_init_config_missing_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let cwd = temp_dir.path().join("missing");

        let (stdout, stderr, result) =
            Tester::new().with_cwd(cwd.clone()).test_output_with_stderr(&["--init"]);

        assert_eq!(stdout, "");
        assert_eq!(stderr, "Failed to create configuration file\n");
        assert!(matches!(result, CliRunResult::ConfigFileInitFailed));
        assert_eq!(result.report(), std::process::ExitCode::FAILURE);
        assert!(!cwd.exists());
    }

    #[test]
    fn test_overrides() {
        // This is split into three to avoid creating a snapshot with a filename too large to be usable on Windows.
        let tester = Tester::new().with_cwd("fixtures/cli/overrides".into());
        tester.test_and_snapshot(&["-c", ".oxlintrc.json", "test.js"]);
        tester.test_and_snapshot(&["-c", ".oxlintrc.json", "test.ts"]);
        tester.test_and_snapshot(&["-c", ".oxlintrc.json", "other.jsx"]);
    }

    #[test]
    fn test_rule_count_includes_override_only_rules() {
        let args = &["demo.ts"];
        Tester::new().with_cwd("fixtures/issue_19891".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_overrides_directories() {
        let args =
            &["-c", "fixtures/cli/overrides/directories-config.json", "fixtures/cli/overrides"];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_overrides_envs_and_global() {
        let args = &["-c", ".oxlintrc.json", "."];
        Tester::new().with_cwd("fixtures/cli/overrides_env_globals".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_ignore_patterns() {
        let args = &["-c", "./test/eslintrc.json", "--ignore-pattern", "*.ts", "."];

        Tester::new()
            .with_cwd("fixtures/cli/config_ignore_patterns/with_oxlintrc".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_config_ignore_patterns_extension() {
        let args = &[
            "-c",
            "fixtures/cli/config_ignore_patterns/ignore_extension/eslintrc.json",
            "fixtures/cli/config_ignore_patterns/ignore_extension",
        ];

        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_config_ignore_patterns_special_extension() {
        let args = &[
            "-c",
            "fixtures/cli/config_ignore_patterns/ignore_extension/eslintrc.json",
            "fixtures/cli/config_ignore_patterns/ignore_extension/main.js",
        ];

        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_config_ignore_patterns_directory() {
        let args = &["-c", "eslintrc.json"];
        Tester::new()
            .with_cwd("fixtures/cli/config_ignore_patterns/ignore_directory".into())
            .test_and_snapshot(args);
    }

    // Issue: <https://github.com/oxc-project/oxc/pull/7566>
    #[test]
    fn ignore_path_with_relative_files() {
        let args = &[
            "--ignore-path",
            "fixtures/cli/issue_7566/.oxlintignore",
            "fixtures/cli/issue_7566/tests/main.js",
            "fixtures/cli/issue_7566/tests/function/main.js",
        ];
        Tester::new().test_and_snapshot(args);
    }

    #[test]
    fn test_jest_and_vitest_alias_rules() {
        let args_1 = &["-c", "oxlint-jest.json", "test.js"];
        let args_2 = &["-c", "oxlint-vitest.json", "test.js"];
        Tester::new()
            .with_cwd("fixtures/cli/jest_and_vitest_alias_rules".into())
            .test_and_snapshot_multiple(&[args_1, args_2]);
    }

    #[test]
    fn test_eslint_and_typescript_alias_rules() {
        let args_1 = &["-c", "oxlint-eslint.json", "test.js"];
        let args_2 = &["-c", "oxlint-typescript.json", "test.js"];
        Tester::new()
            .with_cwd("fixtures/cli/eslint_and_typescript_alias_rules".into())
            .test_and_snapshot_multiple(&[args_1, args_2]);
    }

    #[test]
    // Test to ensure that a vitest rule based on the jest rule is
    // handled correctly when it has a different name.
    // e.g. `vitest/no-restricted-vi-methods` vs `jest/no-restricted-jest-methods`
    fn test_disable_vitest_rules() {
        let args =
            &["-c", ".oxlintrc-vitest.json", "--report-unused-disable-directives", "test.js"];
        Tester::new().with_cwd("fixtures/cli/disable_vitest_rules".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_two_rules_with_same_rule_name_from_different_plugins() {
        // Issue: <https://github.com/oxc-project/oxc/issues/8485>
        let args = &["-c", ".oxlintrc.json", "test.js"];
        Tester::new()
            .with_cwd("fixtures/cli/two_rules_with_same_rule_name".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_report_unused_directives() {
        let args = &["-c", ".oxlintrc.json", "--report-unused-disable-directives"];

        Tester::new()
            .with_cwd("fixtures/cli/report_unused_directives".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_report_unused_directives_from_config() {
        // Verify that `reportUnusedDisableDirectives` in the config file enables reporting
        // without needing a CLI flag.
        let args = &["-c", ".oxlintrc-with-rudd.json"];

        Tester::new()
            .with_cwd("fixtures/cli/report_unused_directives".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_report_unused_directives_cli_overrides_config() {
        // Verify that the CLI flag takes precedence over the config file value.
        // Config has `reportUnusedDisableDirectives: "warn"`, but CLI passes `off`,
        // so no unused-directive diagnostics should be reported.
        let args =
            &["-c", ".oxlintrc-with-rudd.json", "--report-unused-disable-directives-severity=off"];

        Tester::new()
            .with_cwd("fixtures/cli/report_unused_directives".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_report_unused_directives_with_oxlint_prefix_only() {
        let args = &["-c", ".oxlintrc.json", "--report-unused-disable-directives"];

        Tester::new()
            .with_cwd("fixtures/cli/report_unused_directives_oxlint_only".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_root_config_ancestor() {
        Tester::new()
            .with_cwd("fixtures/cli/root_config_ancestor/cwd".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_nested_config() {
        let args = &[];
        Tester::new().with_cwd("fixtures/cli/nested_config".into()).test_and_snapshot(args);

        let args = &["--disable-nested-config"];
        Tester::new().with_cwd("fixtures/cli/extends_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_subdirectory() {
        // This tests the specific scenario from issue #10156
        // where a file is located in a subdirectory of a directory with a config file
        let args = &["package3-deep-config"];
        Tester::new().with_cwd("fixtures/cli/nested_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_subdirectory_as_cwd() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/cli/nested_config/package4-as-cwd".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_explicit_config_precedence() {
        // `--config` takes absolute precedence over nested configs, and will be used for
        // linting all files rather than the nested configuration files.
        let args = &["--config", "oxlint-no-console.json"];
        Tester::new().with_cwd("fixtures/cli/nested_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_filter_precedence() {
        // CLI arguments take precedence over nested configs, but apply over top of the nested
        // config files, rather than replacing them.
        let args = &["-A", "no-console"];
        Tester::new().with_cwd("fixtures/cli/nested_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_explicit_config_and_filter_precedence() {
        // Combining `--config` and CLI filters should make the passed config file be
        // used for all files, but still override any rules specified in the config file.
        let args = &["-A", "no-console", "--config", "oxlint-no-console.json"];
        Tester::new().with_cwd("fixtures/cli/nested_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_extends_explicit_config() {
        // Check that referencing a config file that extends other config files works as expected
        let args = &["--config", "extends_rules_config.json", "console.js"];
        Tester::new().with_cwd("fixtures/cli/extends_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_extends_extends_config() {
        // Check that using a config that extends a config which extends a config works
        let args = &["--config", "relative_paths/extends_extends_config.json", "console.js"];
        Tester::new().with_cwd("fixtures/cli/extends_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_extends_overrides() {
        // Check that using a config with overrides works as expected
        let args = &["overrides"];
        Tester::new().with_cwd("fixtures/cli/extends_config".into()).test_and_snapshot(args);

        // Check that using a config which extends a config with overrides works as expected
        let args = &["overrides_same_directory"];
        Tester::new().with_cwd("fixtures/cli/extends_config".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_nested_config_multi_file_analysis_imports() {
        let args = &["issue_10054"];
        Tester::new().with_cwd("fixtures/cli".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_cross_modules_with_nested_config() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/cli/cross_module_nested_config".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_cross_modules_with_extended_config() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/cli/cross_module_extended_config".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_import_plugin_being_enabled_correctly() {
        // https://github.com/oxc-project/oxc/pull/10597
        let args = &["--import-plugin", "-D", "import/no-cycle"];
        Tester::new().with_cwd("fixtures/cli/import-cycle".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_import_plugin_multi_group() {
        // Regression test for overlapping import-graph groups.
        // The CLI tester uses a 1-thread pool, so `group_size` is 4 and two groups are open at once.
        // Groups take files longest path first, so the `_` padding in the fixture names sets the batches:
        // 0. `hub`, `closed_*`: a chain into `hub` that finishes on its own.
        // 1. `cycle_a`, `diamond_*`: `cycle_a` imports `hub` from the finished group 0.
        // 2. `cycle_b`: `cycle_b` and `cycle_a` import each other, so groups 1 and 2 merge.
        let args = &["--import-plugin", "-D", "import/no-cycle", "."];
        Tester::new()
            .with_cwd("fixtures/cli/import_plugin_multi_group".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_no_cycle_script_sections() {
        // Each `<script>` of `card.svelte` is its own module record, and imports of the file resolve
        // to its last section. The module script is in a cycle through `registry.ts` only because
        // the walks match the file by path. `registry.ts` itself is not reported: its import lands
        // on the instance script, which never leads back to it.
        Tester::new()
            .with_cwd("fixtures/cli/no_cycle_script_sections".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_import_plugin_dependency_with_semantic_error() {
        // Only `index.js` is linted. Files and `<script>` sections with semantic errors have no module
        // record, so `import/named` reports only the imports of `valid.js` and of the valid section
        // of `sections.vue`.
        let args = &["index.js"];
        Tester::new()
            .with_cwd("fixtures/cli/import_dependency_semantic_error".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_import_plugin_detects_cycles_with_auto_discovered_tsconfig_paths() {
        let args = &["--import-plugin", "-D", "import/no-cycle", "deep/src/dep-a.ts"];
        Tester::new().with_cwd("fixtures/lsp/ts_path_alias".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_rule_config_being_enabled_correctly() {
        let args = &["-c", ".oxlintrc.json"];
        Tester::new().with_cwd("fixtures/cli/issue_11054".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_plugins_in_overrides_enabled_correctly() {
        let args = &["-c", ".oxlintrc.json"];
        Tester::new().with_cwd("fixtures/cli/overrides_with_plugin".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_plugins_inside_overrides_categories_enabled_correctly() {
        let args = &["-c", ".oxlintrc.json"];
        Tester::new().with_cwd("fixtures/cli/issue_10394".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_jsx_a11y_label_has_associated_control() {
        let args = &["-c", ".oxlintrc.json"];
        Tester::new().with_cwd("fixtures/cli/issue_11644".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_dot_folder() {
        Tester::new().with_cwd("fixtures/cli/dot_folder".into()).test_and_snapshot(&[]);
    }

    #[test]
    fn test_rules_json_output() {
        let args = &["--rules", "-f=json"];
        let (stdout, _) = Tester::new().with_cwd("fixtures".into()).test_output(args);

        // Parse output as JSON array. If parsing fails, the test will fail.
        let rules: Vec<serde_json::Value> =
            serde_json::from_str(&stdout).expect("Failed to parse JSON");
        assert!(!rules.is_empty(), "The rules list should not be empty");

        // Ensure that the number of rules matches the RULES constant, all rules should be listed.
        assert_eq!(rules.len(), RULES.len(), "The number of rules should match the RULES constant");

        // Validate the structure of JSON objects.
        for rule in &rules {
            let rule_obj = rule.as_object().unwrap();
            assert!(rule_obj.contains_key("scope"), "Rule should contain 'scope' field");
            assert!(rule_obj.contains_key("value"), "Rule should contain 'value' field");
            assert!(rule_obj.contains_key("category"), "Rule should contain 'category' field");
            assert!(rule_obj.contains_key("type_aware"), "Rule should contain 'type_aware' field");
            assert!(rule_obj.contains_key("fix"), "Rule should contain 'fix' field");
            assert!(rule_obj.contains_key("default"), "Rule should contain 'default' field");
            assert!(rule_obj.contains_key("docs_url"), "Rule should contain 'docs_url' field");
            assert!(
                rule_obj.contains_key("recommended"),
                "Rule should contain 'recommended' field"
            );
        }

        // Verify that the rules list is sorted by scope and value.
        let rule_names: Vec<(&str, &str)> = rules
            .iter()
            .map(|rule| {
                let obj = rule.as_object().unwrap();
                (obj["scope"].as_str().unwrap(), obj["value"].as_str().unwrap())
            })
            .collect();
        assert!(rule_names.is_sorted(), "The rules list should be sorted by scope and value");

        for (scope, value, expected) in [
            ("eslint", "no-implied-eval", false),
            ("typescript", "no-implied-eval", true),
            ("typescript", "prefer-string-starts-ends-with", false),
            ("unicorn", "prefer-string-starts-ends-with", true),
            ("vue", "no-dupe-keys", false),
            ("eslint", "no-dupe-keys", true),
        ] {
            let rule = rules
                .iter()
                .find(|rule| rule["scope"] == scope && rule["value"] == value)
                .unwrap_or_else(|| panic!("Missing rule {scope}/{value}"));
            assert_eq!(rule["default"], expected, "Incorrect default for {scope}/{value}");
        }
    }

    #[test]
    fn test_rules_markdown_output_uses_qualified_rule_names() {
        let (stdout, _) = Tester::new().with_cwd("fixtures".into()).test_output(&["--rules"]);

        for (plugin, name, expected) in [
            ("eslint", "no-implied-eval", ""),
            ("typescript", "no-implied-eval", "✅"),
            ("typescript", "prefer-string-starts-ends-with", ""),
            ("unicorn", "prefer-string-starts-ends-with", "✅"),
            ("vue", "no-dupe-keys", ""),
            ("eslint", "no-dupe-keys", "✅"),
        ] {
            let row = markdown_rule_row(&stdout, plugin, name);
            assert_eq!(row[2], expected, "Incorrect default for {plugin}/{name}");
            assert_eq!(row[3], expected, "Incorrect enabled state for {plugin}/{name}");
        }
    }

    #[test]
    fn test_disable_directive_issue_13311() {
        // Test that exhaustive-deps diagnostics are reported at the dependency array
        // so that disable directives work correctly
        // Issue: https://github.com/oxc-project/oxc/issues/13311
        let args = &["test.jsx", "test2.d.ts"];
        Tester::new()
            .with_cwd("fixtures/cli/disable_directive_issue_13311".into())
            .test_and_snapshot(args);
    }

    // ToDo: `tsgolint` does not support `big-endian`?
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint() {
        let args = &["--type-aware"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_silent() {
        let args = &["--type-aware", "--silent"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config() {
        // TODO: test with other rules as well once diagnostics are more stable
        let args = &["--type-aware", "-c", "config-test.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_via_config_file() {
        let args = &["-c", "config-type-aware.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_type_aware_applies_to_overrides() {
        let args = &["-c", "config-type-aware-with-overrides.json", "no-floating-promises.ts"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_type_aware_false() {
        let args = &["-c", "config-type-aware-false.json", "no-floating-promises.ts"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_type_aware_false_overridden_by_cli_flag() {
        let args =
            &["--type-aware", "-c", "config-type-aware-false.json", "no-floating-promises.ts"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_type_aware_false_disables_overrides() {
        let args =
            &["-c", "config-type-aware-false-with-overrides.json", "no-floating-promises.ts"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    /// `reportUnusedDisableDirectives` is resolved per file, so a package can turn it on without
    /// the rest of the monorepo reporting unused directives, and a package which leaves it unset
    /// does not inherit the value of the root config.
    #[test]
    fn test_nested_config_report_unused_directives() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_report_unused_directives".into())
            .test_and_snapshot(&[]);
    }

    /// `options.respectEslintDisableDirectives` of a nested config only applies to the files it
    /// governs: `pkg` reports the `debugger` its `eslint-disable` comment would hide, the root
    /// keeps respecting it.
    #[test]
    fn test_nested_config_respect_eslint_disable_directives() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_respect_eslint_disable_directives".into())
            .test_and_snapshot(&[]);
    }

    /// `denyWarnings` and `maxWarnings` decide the process exit code, so they stay root-only.
    /// A nested config which sets one of them gets a warning and keeps working, instead of being
    /// dropped entirely. See <https://github.com/oxc-project/oxc/issues/19937>.
    #[test]
    fn test_nested_config_root_only_option_warns() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_root_only_option".into())
            .test_and_snapshot(&[]);
    }

    /// The formats with a shape for a problem which is not about a linted file report the nested
    /// config warning there, the others leave it out: `github` prints it, `unix` does not.
    #[test]
    fn test_nested_config_root_only_option_warning_formats() {
        let tester = Tester::new().with_cwd("fixtures/cli/nested_root_only_option".into());
        tester.test_and_snapshot(&["--format=github"]);
        tester.test_and_snapshot(&["--format=unix"]);
    }

    /// The configs which ask for type checking are named, except when none of them has a file.
    #[test]
    fn test_type_check_without_type_aware_message() {
        let cwd = std::path::Path::new("/root");
        let nested = std::path::Path::new("/root/packages/app/.oxlintrc.json");

        let message = super::type_check_without_type_aware_message(&[None], cwd);
        assert!(!message.contains("is set in"), "{message}");
        assert!(message.contains("Enable `options.typeAware` in your config"), "{message}");

        let message = super::type_check_without_type_aware_message(&[Some(nested)], cwd);
        assert!(message.contains("is set in: packages/app/.oxlintrc.json\n"), "{message}");

        let message = super::type_check_without_type_aware_message(&[None, Some(nested)], cwd);
        assert!(
            message.contains("is set in: a config without a file, packages/app/.oxlintrc.json\n"),
            "{message}"
        );
    }

    /// A nested `typeCheck` with no config enabling `typeAware` stops the run, and the message
    /// names the config which asked for it.
    #[test]
    fn test_nested_config_type_check_without_type_aware() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_type_check_without_type_aware".into())
            .test_and_snapshot(&[]);
    }

    /// A nested `typeCheck` only type-checks the files its config governs, so it is not warned
    /// about, with or without `--type-check`.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_nested_config_type_check() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_nested_type_check".into())
            .test_and_snapshot_multiple(&[&[], &["--type-check"]]);
    }

    /// A run which stops on a fatal error reports no config warning: the nested `denyWarnings`
    /// here is dropped along with the run, which fails on `--type-check` without type-aware
    /// linting.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_nested_config_warnings_are_dropped_on_fatal_type_check() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_root_only_option".into())
            .test_and_snapshot(&["--type-check"]);
    }

    /// `--quiet` hides warnings, including the ones about nested configs.
    #[test]
    fn test_nested_config_root_only_option_warning_quiet() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_root_only_option".into())
            .test_and_snapshot(&["--quiet"]);
    }

    /// `options.typeAware` in a nested config only enables type-aware linting for the files that
    /// config governs. `packages/plain` enables the same rule without `typeAware`, and must not
    /// report it. See <https://github.com/oxc-project/oxc/issues/19937>.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_nested_config_type_aware() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_nested_type_aware".into())
            .test_and_snapshot(&[]);
    }

    /// `options` is not inherited from the root config, so `extends` is how a package picks up a
    /// shared `typeAware`. End-to-end check of the recommended monorepo pattern.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_nested_config_type_aware_from_extends() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_nested_type_aware_extends".into())
            .test_and_snapshot(&[]);
    }

    /// `--type-aware` applies to every file, including the packages whose config does not enable
    /// it.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_nested_config_type_aware_forced_by_cli_flag() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_nested_type_aware".into())
            .test_and_snapshot(&["--type-aware"]);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_error() {
        let args = &["--type-aware", "--type-check"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    /// `options.typeCheck` is never inherited, so a root config which enables it leaves every
    /// type-aware package which does not set it un-type-checked, which is warned about once per
    /// package. Only `index.ts` (governed by the root config, which type-checks) has a type
    /// error, so one file carries a diagnostic and the warning stands alone: whether the
    /// installed `tsgolint` honours the per-config `type_check` field for `packages/app` is
    /// covered by the payload tests in `oxc_linter::tsgolint`.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_root_type_check_warns_about_nested_configs_without_it() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_root_type_check".into())
            .test_and_snapshot(&[]);
    }

    /// A nested `typeCheck` with no `typeAware` of its own type-checks nothing. That stops the run
    /// only when no config enables `typeAware`: here the root config does, so it is a warning.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_nested_config_type_check_without_type_aware_in_type_aware_run() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_type_check_with_type_aware_root".into())
            .test_and_snapshot(&[]);
    }

    /// `--type-check` is merged into the root config, which sets nothing itself: the root is not
    /// reported as setting `typeCheck` without `typeAware`.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_type_check_flag_does_not_warn_about_a_root_which_sets_nothing() {
        Tester::new()
            .with_cwd("fixtures/cli/nested_type_aware_type_check_flag".into())
            .test_and_snapshot(&["--type-check"]);
    }

    /// `--type-check` on top of a config which sets `typeCheck` without `typeAware`: the fatal
    /// message is the flag's, and the only one printed.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_config_type_check_without_type_aware_and_flag_is_fatal() {
        let args = &["--type-check", "-c", "config-type-check-without-type-aware.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only() {
        let args = &["--type-check-only"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only_skips_rules() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_type_check_only_rules".into())
            .test_and_snapshot_multiple(&[
                &["--type-check-only", "index.ts"],
                &["--type-check-only", "type-error.ts"],
            ]);
    }

    /// `--type-check-only` type-checks every file, whatever `options.typeCheck` says: the config
    /// here enables `typeAware` and turns `typeCheck` off.
    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only_overrides_config_type_check() {
        let args = &["--type-check-only", "-c", "config-type-check-false.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only_reports_syntax_errors() {
        let args = &["--type-check-only"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_type_check_only_syntax_error".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only_reports_partial_loader_syntax_errors() {
        let args = &["--type-check-only"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_type_check_only_svelte_syntax_error".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_requires_type_aware() {
        let args = &["--type-check"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_via_config_file() {
        let args = &["-c", "config-type-check.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_with_zero_rules_enabled() {
        let args = &["-c", "config-type-check-zero-rules.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_programs() {
        let cases: &[(&str, &[&[&str]])] = &[
            (
                "inferred",
                &[
                    &["--type-check-only", "inferred/index.ts"],
                    &["--type-check-only", "inferred/global.ts", "inferred/uses-global.ts"],
                    &["--type-check-only", "inferred/clean.ts"],
                    &["--type-check-only", "project/index.ts", "inferred/index.ts"],
                ],
            ),
            (
                "project",
                &[
                    &["--type-check-only", "project/index.ts", "project/other.ts"],
                    &["--type-check-only", "project/index.ts"],
                    &["--type-check-only", "project/clean.ts"],
                    &["--type-check-only", "project/excluded/index.ts"],
                ],
            ),
            (
                "multiple_projects",
                &[
                    &["--type-check-only", "projects/strict/index.ts", "project/index.ts"],
                    &["--type-check-only", "project/index.ts", "project/nested/index.ts"],
                ],
            ),
            (
                "references",
                &[
                    &["--type-check-only", "references/app/index.ts"],
                    &["--type-check-only", "references"],
                    &[
                        "--type-check-only",
                        "references/app/index.ts",
                        "references/tool/index.ts",
                        "references/lib/index.ts",
                        "references/core/index.ts",
                    ],
                    &["--type-check-only", "overlapping/index.ts", "overlapping/child/index.ts"],
                    // The pinned backend skips type errors in circular projects, so these snapshots show success.
                    // Upstream: https://github.com/microsoft/TypeScript/issues/65358
                    &["--type-check-only", "circular/a/index.ts"],
                    &["--type-check-only", "circular/b/index.ts"],
                    &["--type-check-only", "circular/a/index.ts", "circular/b/index.ts"],
                ],
            ),
        ];

        for (name, args) in cases {
            Tester::new()
                .with_cwd("fixtures/cli/tsgolint_type_check_programs".into())
                .test_and_snapshot_named(&format!("tsgolint_type_check_{name}"), args);
        }
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_rule_modes() {
        let modes: &[&[&str]] = &[
            &["--type-aware", "--type-check"],
            &["--type-aware", "--type-check", "-A", "all"],
            &["--type-aware", "--type-check", "-A", "all", "-D", "no-debugger"],
        ];
        let args: Vec<Vec<&str>> =
            ["inferred/index.ts", "project/index.ts", "references/app/index.ts"]
                .iter()
                .flat_map(|path| modes.iter().map(move |mode| [*mode, &[*path]].concat()))
                .collect();
        let args: Vec<&[&str]> = args.iter().map(Vec::as_slice).collect();

        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_type_check_programs".into())
            .test_and_snapshot_named("tsgolint_type_check_rule_modes", &args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_with_mixed_rule_groups() {
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_type_check_programs".into())
            .test_and_snapshot_named(
                "tsgolint_type_check_mixed_rule_groups",
                &[
                    &[
                        "--type-aware",
                        "--type-check",
                        "-c",
                        "mixed-rules.json",
                        "project/index.ts",
                        "project/other.ts",
                    ],
                    &[
                        "--type-check-only",
                        "-c",
                        "mixed-rules.json",
                        "project/index.ts",
                        "project/other.ts",
                    ],
                ],
            );
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_tsconfig_is_for_import_resolution() {
        Tester::new().test_and_snapshot_named(
            "tsgolint_type_check_tsconfig",
            &[&[
                "--type-check-only",
                "--tsconfig",
                "fixtures/cli/tsgolint_type_check_programs/project/tsconfig.json",
                "fixtures/cli/tsgolint_type_check_programs/projects/strict/index.ts",
            ]],
        );
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_false_via_config_file() {
        let args = &["-c", "config-type-check-false.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_false_overridden_by_cli_flag() {
        let args = &["--type-check", "-c", "config-type-check-false.json"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_type_check_only_rejects_fix_flags() {
        let tester = Tester::new().with_cwd("fixtures/cli/tsgolint_type_error".into());
        tester.test_and_snapshot(&["--type-check-only", "--fix"]);
        tester.test_and_snapshot_named(
            "tsgolint_type_check_only_fix_flags",
            &[
                &["--type-check-only", "--fix-suggestions"],
                &["--type-check-only", "--fix-dangerously"],
            ],
        );
    }

    #[test]
    fn test_max_warnings_via_config_file() {
        let args = &["-c", "config-max-warnings.json", "debugger.js"];
        Tester::new().with_cwd("fixtures/cli/linter".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_max_warnings_overridden_by_cli_flag() {
        let args = &["--max-warnings", "1", "-c", "config-max-warnings.json", "debugger.js"];
        Tester::new().with_cwd("fixtures/cli/linter".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_deny_warnings_via_config_file() {
        let args = &["-c", "config-deny-warnings.json", "debugger.js"];
        Tester::new().with_cwd("fixtures/cli/linter".into()).test_and_snapshot(args);
    }

    #[test]
    fn test_deny_warnings_overridden_by_cli_flag() {
        let args = &["--deny-warnings", "-c", "config-deny-warnings-false.json", "debugger.js"];
        Tester::new().with_cwd("fixtures/cli/linter".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_tsgolint_no_typescript_files() {
        // tsgolint shouldn't run when no files need type aware linting
        let args = &["--type-aware", "test.svelte"];
        Tester::new().with_cwd("fixtures/cli/tsgolint".into()).test_and_snapshot(args);
    }

    #[cfg(not(target_endian = "big"))]
    #[test]
    fn test_tsgolint_unused_disable_directives() {
        // Test that unused disable directives are reported with type-aware rules
        let args = &["--type-aware", "--report-unused-disable-directives", "unused.ts"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_disable_directives".into())
            .test_and_snapshot(args);
    }

    #[cfg(not(target_endian = "big"))]
    #[test]
    fn test_tsgolint_disable_directives() {
        // Test that disable directives work with type-aware rules
        let args = &["--type-aware"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_disable_directives".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_config_error() {
        let args = &["--type-aware"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_config_error".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_failure() {
        // The fixture has a fake `tsgolint` that exits with an error.
        // The failure is reported on the file it concerns, next to the diagnostics from regular
        // linting, and the run ends with `TsGoLintError`.
        let args = &["--type-aware"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_failure".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_tsconfig_extends_config_err() {
        let args = &["--type-aware", "-D", "no-floating-promises"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_tsconfig_extends_config_err".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_rule_options() {
        // Test that rule options are correctly passed to tsgolint
        // See: https://github.com/oxc-project/oxc/issues/16182
        let args = &["--type-aware"];
        Tester::new().with_cwd("fixtures/cli/tsgolint_rule_options".into()).test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_same_name_rule_severity_with_overrides() {
        // `unicorn/prefer-string-starts-ends-with` must not change the severity of the typescript rule
        // See: https://github.com/oxc-project/oxc/issues/28136
        let args = &["a.ts", "b.tsx"];
        Tester::new()
            .with_cwd("fixtures/cli/tsgolint_same_name_overrides".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_tsgolint_fix() {
        Tester::new().test_fix_with_args(
            "fixtures/cli/tsgolint_fix/fix.ts",
            "// This file has a fixable tsgolint error: no-unnecessary-type-assertion
// The type assertion `as string` is unnecessary because str is already a string
const str: string = 'hello';
const redundant = str as string;

export { redundant };
",
            "// This file has a fixable tsgolint error: no-unnecessary-type-assertion
// The type assertion `as string` is unnecessary because str is already a string
const str: string = 'hello';
const redundant = str;

export { redundant };
",
            &["--type-aware", "-D", "no-unnecessary-type-assertion"],
        );
    }

    #[test]
    fn test_invalid_config_invalid_config_enum() {
        Tester::new().with_cwd("fixtures/cli/invalid_config_enum".into()).test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_extra_options() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_extra_options".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_rule_without_config_but_options() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_rules_without_config".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    // Ensure the config validation works with vitest/no-hooks, which
    // is an alias of jest/no-hooks.
    fn test_invalid_config_invalid_config_with_rule_alias() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_with_rule_alias".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_in_override() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_in_override".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_glob_in_override() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_glob_in_override".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_missing_rule_in_override() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_missing_rule_in_override".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_multiple_rules() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_multiple_rules".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_missing_builtin_rule() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_missing_builtin_rule".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_nested() {
        Tester::new().with_cwd("fixtures/cli/invalid_config_nested".into()).test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_type_difference() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_type_difference".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_extends() {
        Tester::new().with_cwd("fixtures/cli/extends_invalid_config".into()).test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_sort_imports() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_sort_imports".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_valid_complex_config() {
        Tester::new().with_cwd("fixtures/cli/valid_complex_config".into()).test_and_snapshot(&[]);
    }

    /// Test that rules with dummy `config = Value` declarations can accept
    /// configuration options without errors. This test should be removed in
    /// the future, once these rules have been updated to use proper config
    /// structs.
    #[test]
    fn test_valid_config_rules_with_dummy_config() {
        Tester::new()
            .with_cwd("fixtures/cli/valid_config_rules_with_dummy_config".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_complex_enum() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_complex_enum".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_invalid_config_invalid_config_tuple_rules() {
        Tester::new()
            .with_cwd("fixtures/cli/invalid_config_tuple_rules".into())
            .test_and_snapshot(&[]);
    }

    #[test]
    fn test_no_js_runtime() {
        let args = &[];
        Tester::new().with_cwd("fixtures/cli/no_js_runtime".into()).test_and_snapshot(args);
    }
}

#[cfg(test)]
mod suppression {

    use crate::{
        cli::CliRunResult,
        tester::{SuppressionTester, Tester},
    };

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn file_not_detected_report_all_errors() {
        let args = &["--type-aware", "--type-check"];
        Tester::new()
            .with_cwd("fixtures/suppression/file_not_detected_report_all_errors".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_diagnostics_filtered_if_count_is_the_same() {
        let args = &["--type-aware", "--type-check"];
        Tester::new()
            .with_cwd("fixtures/suppression/diagnostics_filtered_if_count_is_the_same".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_suppress_all_hides_errors_with_existing_file() {
        // When --suppress-all is used on an existing suppressions file,
        // error diagnostics should be suppressed, matching ESLint behavior.
        let args = &["--suppress-all", "--type-aware", "--type-check"];
        let (stdout, result) = Tester::new()
            .with_cwd("fixtures/suppression/diagnostics_filtered_if_count_is_the_same".into())
            .test_output(args);
        assert!(
            matches!(result, CliRunResult::LintSucceeded),
            "Expected LintSucceeded with --suppress-all, got {result:?}"
        );
        // Only TS type-check errors and warnings should remain.
        assert!(
            !stdout.contains("eslint(no-console)"),
            "no-console error should be suppressed with --suppress-all.\nOutput: {stdout}"
        );
        assert!(
            !stdout.contains("typescript-eslint(await-thenable)"),
            "await-thenable error should be suppressed with --suppress-all.\nOutput: {stdout}"
        );
        assert!(
            !stdout.contains("typescript-eslint(array-type)"),
            "array-type error should be suppressed with --suppress-all.\nOutput: {stdout}"
        );
    }

    #[test]
    #[cfg(all(not(target_os = "windows"), not(target_endian = "big")))]
    fn test_suppress_all_does_not_write_file_when_tsgolint_fails() {
        // The fixture has a fake `tsgolint` that exits with an error.
        // The suppression file is not written, because the lint results are incomplete.
        let args = &["--suppress-all", "--type-aware"];
        let (stdout, result) =
            Tester::new().with_cwd("fixtures/cli/tsgolint_failure".into()).test_output(args);
        // Remove the file before the assertions, so that a failed test does not leave it behind.
        let suppression_file = std::env::current_dir()
            .unwrap()
            .join("fixtures/cli/tsgolint_failure/oxlint-suppressions.json");
        let file_exists = suppression_file.exists();
        let _ = std::fs::remove_file(&suppression_file);
        assert!(
            matches!(result, CliRunResult::TsGoLintError),
            "Expected TsGoLintError, got {result:?}.\nOutput: {stdout}"
        );
        assert!(!file_exists, "The suppression file should not be written when tsgolint fails");
    }

    #[test]
    fn test_only_file_diffs_are_reported() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/suppression/only_file_diffs_are_reported".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_eslint_file_format() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/suppression/eslint_file_format".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_decreased_violations_are_reported() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/suppression/decreased_violations_are_reported".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_no_false_positive_after_suppress_all() {
        // After --suppress-all creates a suppressions file with only error-level rules,
        // a re-run without --suppress-all should NOT report "new violations not covered"
        // just because some files have only warning-level violations.
        // This matches ESLint behavior: a clean re-run after suppression is silent with exit 0.
        let args = &[];
        let (stdout, result) = Tester::new()
            .with_cwd("fixtures/suppression/no_false_positive_after_suppress_all".into())
            .test_output(args);
        assert!(
            !stdout.contains("new violations not covered"),
            "False positive: warnings-only files should not be reported as new violations.\nOutput: {stdout}"
        );
        assert!(
            !matches!(result, CliRunResult::LintFoundErrors),
            "Expected no errors (warnings-only files should not count), got {result:?}"
        );
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_type_check_only_does_not_validate_regular_rule_suppressions() {
        Tester::new()
            .with_cwd("fixtures/suppression/type_check_only_with_regular_rule".into())
            .test_and_snapshot_multiple(&[&["index.ts"], &["--type-check-only", "index.ts"]]);
    }

    #[test]
    fn test_type_check_only_rejects_suppression_update_flags() {
        Tester::new()
            .with_cwd("fixtures/suppression/type_check_only_with_regular_rule".into())
            .test_and_snapshot_named(
                "tsgolint_type_check_only_suppression_flags",
                &[
                    &["--type-check-only", "--suppress-all", "index.ts"],
                    &["--type-check-only", "--prune-suppressions", "index.ts"],
                ],
            );
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_prune_errors_warning() {
        let args = &["--type-aware", "--type-check"];
        Tester::new()
            .with_cwd("fixtures/suppression/fixed_violations_are_reported".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_unpruned_suppressions_exit_code() {
        // When there are stale suppressions, exit code should be 2
        let args = &["--type-aware", "--type-check"];
        let (_stdout, result) = Tester::new()
            .with_cwd("fixtures/suppression/fixed_violations_are_reported".into())
            .test_output(args);
        assert!(
            matches!(result, CliRunResult::LintUnprunedSuppressions),
            "Expected LintUnprunedSuppressions (exit code 2), got {result:?}"
        );
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_report_one_new_error_but_filter_the_rest() {
        let args = &["--type-aware", "--type-check"];
        Tester::new()
            .with_cwd("fixtures/suppression/reports_new_errors_and_filter_existing".into())
            .test_and_snapshot(args);
    }

    #[test]
    fn test_file_malformed() {
        let args = &[];
        Tester::new()
            .with_cwd("fixtures/suppression/file_malformed".into())
            .test_and_snapshot(args);
    }

    #[test]
    #[ignore = "disabled while big-endian CI runs on PRs"]
    fn test_happy_path() {
        let args = &["--suppress-all", "--type-aware", "--type-check"];
        let suppression = SuppressionTester::new()
            .with_cwd("project_without_suppression_detected")
            .with_setup_file(false)
            .with_expected_file(true);

        suppression.test(args);

        let (stdout, result) = Tester::new()
            .with_cwd("fixtures/suppression/project_without_suppression_detected".into())
            .test_output(args);
        // --suppress-all should exit with success (matching ESLint behavior)
        assert!(
            matches!(result, CliRunResult::LintSucceeded),
            "Expected LintSucceeded, got {result:?}"
        );

        // The error comes from the type check error. Type check errors aren't filtered
        assert!(stdout.contains("Found 3 warnings and 2 errors."), "Unexpected errors found");
    }

    #[test]
    fn test_no_diagnostics_with_suppress_all() {
        SuppressionTester::new()
            .with_cwd("no_diagnostics_with_suppress_all")
            .with_setup_file(false)
            .with_expected_file(true)
            .test(&["--suppress-all"]);
    }

    #[test]
    fn test_pruning_without_file_does_not_create_one() {
        // This diverges from ESLint now, but probably not a big deal either way
        SuppressionTester::new()
            .with_cwd("pruning_cannot_create_a_file")
            .with_setup_file(false)
            .with_expected_file(false)
            .test(&["--prune-suppressions", "--type-aware", "--type-check"]);
    }

    #[test]
    fn test_prune_removes_deleted_file_entries() {
        SuppressionTester::new()
            .with_cwd("prune_deleted_file")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--prune-suppressions"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_only_non_fixed_diagnostics_are_reported() {
        SuppressionTester::new()
            .with_cwd("only_non_fixed_diagnostics_are_reported")
            .with_setup_file(false)
            .with_expected_file(true)
            .with_backup_file(false)
            .with_files_fixed(true)
            .test(&["--fix", "--suppress-all", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_update_file_after_fixing() {
        SuppressionTester::new()
            .with_cwd("update_file_after_fixing")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(false)
            .test(&["--fix", "--suppress-all", "--type-aware", "--type-check"]);
    }

    #[test]
    fn test_not_update_dangerous_fix_violation_with_fix_only() {
        SuppressionTester::new()
            .with_cwd("not_update_dangerous_fix_violation_with_fix_only")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(true)
            .test(&["--fix", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_updated_dangerous_fix() {
        SuppressionTester::new()
            .with_cwd("updated_dangerous_fix")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(true)
            // Adding both fix see https://github.com/oxc-project/oxc/pull/13366, https://github.com/oxc-project/oxc/issues/12491
            .test(&[
                "--fix",
                "--fix-suggestions",
                "--fix-dangerously",
                "--type-aware",
                "--type-check",
            ]);
    }

    #[test]
    fn test_not_filtered_suggestion_fix_not_applied() {
        SuppressionTester::new()
            .with_cwd("not_update_suggestion_fix_violation_with_fix_only")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(true)
            .test(&["--fix", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_updated_suggestion_fix_applied() {
        SuppressionTester::new()
            .with_cwd("updated_suggestion_fix")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(true)
            .test(&["--fix", "--fix-suggestions", "--type-aware", "--type-check"]);
    }

    #[test]
    fn test_with_suppress_all_arg_and_pruned_errors() {
        SuppressionTester::new()
            .with_cwd("with_suppress_all_arg_and_pruned_errors")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--suppress-all", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_prunning_errors_update_the_file_when_errors_are_pruned() {
        SuppressionTester::new()
            .with_cwd("with_arg_and_pruned_errors")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--prune-suppressions", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_suppressiong_errors_update_the_file_when_errors_are_increased() {
        SuppressionTester::new()
            .with_cwd("with_arg_and_increased_errors")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--suppress-all", "--type-aware", "--type-check"]);
    }

    #[test]
    fn test_prunning_errors_update_the_file_when_errors_are_increased() {
        SuppressionTester::new()
            .with_cwd("with_arg_and_increased_errors_prune")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--prune-suppressions", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_suppressing_errors_update_the_file_when_errors_are_decreased() {
        SuppressionTester::new()
            .with_cwd("with_arg_and_decreased_errors")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--suppress-all", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg_attr(target_endian = "big", ignore = "disabled on big-endian")]
    fn test_prunning_errors_update_the_file_when_errors_are_decreased() {
        SuppressionTester::new()
            .with_cwd("with_arg_and_decreased_errors_prune")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .test(&["--prune-suppressions", "--type-aware", "--type-check"]);
    }

    #[test]
    #[cfg(not(target_endian = "big"))]
    fn test_fixing_only_ts_go_errors() {
        SuppressionTester::new()
            .with_cwd("fixing_only_ts_go_errors")
            .with_setup_file(true)
            .with_expected_file(true)
            .with_backup_file(true)
            .with_files_fixed(true)
            .test(&["--fix", "--fix-suggestions", "--type-aware", "--type-check"]);
    }

    #[test]
    fn test_type_errors_not_recorded() {
        SuppressionTester::new()
            .with_cwd("type_errors_not_recorded")
            .with_setup_file(false)
            .with_expected_file(false)
            .with_backup_file(false)
            .test(&["--suppress-all", "--type-check"]);
    }
}
