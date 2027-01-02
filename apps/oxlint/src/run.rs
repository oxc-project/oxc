use std::{
    io::BufWriter,
    process::{ExitCode, Termination},
};

use napi::{
    Env, Status,
    bindgen_prelude::{ArrayBuffer, FnArgs, Promise},
    threadsafe_function::ThreadsafeFunction,
};
use napi_derive::napi;

use crate::{init::init_tracing, lint::CliRunner, result::CliRunResult};

// Type of buffer passed to `lintFile` JS callback.
//
// `RawTransferBuffer` is passed to JS as an `ArrayBuffer`. NAPI-RS's TypeScript type def generator
// doesn't know `RawTransferBuffer`, so uses its name as-is in the type of `JsLintFileCb`.
// `RawTransferBufferTsDef` below defines `RawTransferBuffer` as `ArrayBuffer` in the type defs.
//
// JS plugins are only supported on 64-bit little-endian platforms, and `RawTransferBuffer` only exists
// on those platforms. On other platforms, `lintFile` is never called, so use NAPI-RS's `ArrayBuffer`.
cfg_select! {
    all(target_pointer_width = "64", target_endian = "little") => {
        use oxc_napi::raw_transfer::RawTransferBuffer;
    }
    _ => {
        type RawTransferBuffer = ArrayBuffer<'static>;
    }
}

// Only defines `RawTransferBuffer` type in the TypeScript type defs (see above). Not used in Rust.
/// Raw transfer buffer. Passed to JS as an `ArrayBuffer`.
#[napi(js_name = "RawTransferBuffer")]
pub type RawTransferBufferTsDef = ArrayBuffer<'static>;

/// JS callback to load a JS plugin.
#[napi]
pub type JsLoadPluginCb = ThreadsafeFunction<
    // Arguments
    FnArgs<(
        // File URL to load plugin from
        String,
        // Plugin name (either alias or package name).
        // If is package name, it is pre-normalized.
        Option<String>,
        // `true` if plugin name is an alias (takes priority over name that plugin defines itself)
        bool,
        // Workspace URI (e.g. `file:///path/to/workspace`).
        // `None` in CLI mode (single workspace), `Some` in LSP mode.
        Option<String>,
        // Plugin thread pool session ID (`0` in single-isolate mode).
        u32,
        // Target JS worker count (`1` in single-isolate mode).
        u32,
    )>,
    // Return value
    Promise<String>, // `PluginLoadResult`, serialized to JSON
    // Arguments (repeated)
    FnArgs<(String, Option<String>, bool, Option<String>, u32, u32)>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// JS callback to lint a file.
#[napi]
pub type JsLintFileCb = ThreadsafeFunction<
    // Arguments
    FnArgs<(
        String,                    // Absolute path of file to lint
        u32,                       // Buffer ID
        Option<RawTransferBuffer>, // Buffer (optional)
        u32,                       // Cached rule-list ID (`0` when uncached)
        Option<Vec<u32>>, // Array of rule IDs (sent on first registration or when uncached)
        Option<Vec<u32>>, // Array of options IDs (sent on first registration or when uncached)
        u32,              // Cached config ID (`0` when uncached)
        Option<String>,   // Settings for the file, as JSON string (or `None` on cache hit)
        Option<String>,   // Globals for the file, as JSON string (or `None` on cache hit)
        bool,             // Whether to collect per-rule timing information
        Option<String>,   // Workspace URI (`None` in CLI mode, `Some` in LSP mode)
    )>,
    // Return value
    Option<String>, // Success or failure payload serialized to JSON, or `None` if no output
    // Arguments (repeated)
    FnArgs<(
        String,
        u32,
        Option<RawTransferBuffer>,
        u32,
        Option<Vec<u32>>,
        Option<Vec<u32>>,
        u32,
        Option<String>,
        Option<String>,
        bool,
        Option<String>,
    )>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// JS callback to setup configs.
#[napi]
pub type JsSetupRuleConfigsCb = ThreadsafeFunction<
    // Arguments
    String, // Options array, as JSON string
    // Return value
    Option<String>, // `None` for success, or `Some` containing error message
    // Arguments (repeated)
    String,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// JS callback to create a workspace.
#[napi]
pub type JsCreateWorkspaceCb = ThreadsafeFunction<
    // Arguments
    String, // Workspace URI
    // Return value
    Promise<()>,
    // Arguments (repeated)
    String,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// JS callback to destroy a workspace.
#[napi]
pub type JsDestroyWorkspaceCb = ThreadsafeFunction<
    // Arguments
    String, // Workspace URI
    // Return value
    (),
    // Arguments (repeated)
    String,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// JS callback to load JavaScript config files.
#[napi]
pub type JsLoadJsConfigsCb = ThreadsafeFunction<
    // Arguments: Vec of absolute paths to JavaScript/TypeScript config files
    Vec<String>,
    // Return value: JSON string containing success/failure result
    Promise<String>,
    // Arguments (repeated)
    Vec<String>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
struct SessionCleanupGuard(Option<u32>);

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
impl Drop for SessionCleanupGuard {
    fn drop(&mut self) {
        if let Some(sid) = self.0 {
            crate::js_plugins::cleanup_plugin_thread_session(sid);
        }
    }
}

/// NAPI entry point.
///
/// JS side passes in:
/// 1. `args`: Command line arguments (process.argv.slice(2))
/// 2. `load_plugin`: Load a JS plugin from a file path.
/// 3. `setup_rule_configs`: Setup configuration options.
/// 4. `lint_file`: Lint a file.
/// 5. `create_workspace`: Create a workspace.
/// 6. `destroy_workspace`: Destroy a workspace.
/// 7. `load_js_configs`: Load JavaScript config files.
///
/// Returns `true` if linting succeeded without errors, `false` otherwise.
#[expect(clippy::allow_attributes)]
#[allow(clippy::trailing_empty_array, clippy::unused_async)] // https://github.com/napi-rs/napi-rs/issues/2758
#[napi]
pub async fn lint(
    args: Vec<String>,
    load_plugin: JsLoadPluginCb,
    setup_rule_configs: JsSetupRuleConfigsCb,
    lint_file: JsLintFileCb,
    create_workspace: JsCreateWorkspaceCb,
    destroy_workspace: JsDestroyWorkspaceCb,
    load_js_configs: JsLoadJsConfigsCb,
) -> bool {
    lint_impl(
        args,
        load_plugin,
        setup_rule_configs,
        lint_file,
        create_workspace,
        destroy_workspace,
        load_js_configs,
    )
    .await
    .report()
        == ExitCode::SUCCESS
}

/// Run the linter.
async fn lint_impl(
    args: Vec<String>,
    load_plugin: JsLoadPluginCb,
    setup_rule_configs: JsSetupRuleConfigsCb,
    lint_file: JsLintFileCb,
    create_workspace: JsCreateWorkspaceCb,
    destroy_workspace: JsDestroyWorkspaceCb,
    load_js_configs: JsLoadJsConfigsCb,
) -> CliRunResult {
    // Convert String args to OsString for compatibility with bpaf
    let args: Vec<std::ffi::OsString> = args.into_iter().map(std::ffi::OsString::from).collect();

    let command = {
        let cmd = crate::cli::lint_command();
        match cmd.run_inner(&*args) {
            Ok(cmd) => cmd,
            Err(e) => {
                e.print_message(100);
                return if e.exit_code() == 0 {
                    CliRunResult::LintSucceeded
                } else {
                    CliRunResult::InvalidOptionConfig
                };
            }
        }
    };

    // Both LSP and CLI use `tracing` for logging
    init_tracing();

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    let requested_js_workers = if !command.lsp
        && !command.list_rules
        && !command.misc_options.print_config
        && !command.basic_options.init
        && !command.type_check_only
        && command.misc_options.threads != Some(1)
    {
        command
            .misc_options
            .js_threads
            .or_else(|| std::env::var("OXLINT_JS_THREADS").ok().and_then(|v| v.parse().ok()))
            .unwrap_or(1)
            .clamp(1, 64)
    } else {
        1
    };
    #[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
    let requested_js_workers = 1usize;

    if !command.lsp {
        command.handle_threads_with_js_workers(requested_js_workers);
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    let mut _session_guard = SessionCleanupGuard(None);

    // JS plugins are only supported on 64-bit little-endian platforms at present
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    let (external_linter, js_config_loader) = {
        let active_workers = if command.lsp {
            1
        } else {
            requested_js_workers.min(rayon::current_num_threads()).max(1)
        };
        let js_config_loader = Some(crate::js_config::create_js_config_loader(load_js_configs));
        let (external_linter, session_id) = crate::js_plugins::create_external_linter(
            load_plugin,
            setup_rule_configs,
            lint_file,
            create_workspace,
            destroy_workspace,
            active_workers,
        );
        _session_guard.0 = session_id;
        (Some(external_linter), js_config_loader)
    };
    #[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
    let (external_linter, js_config_loader) = {
        let (_, _, _, _, _, _) = (
            load_plugin,
            setup_rule_configs,
            lint_file,
            create_workspace,
            destroy_workspace,
            load_js_configs,
        );
        (None, None)
    };

    // If --lsp flag is set, run the language server
    if command.lsp {
        crate::lsp::run_lsp(external_linter, js_config_loader).await;
        return CliRunResult::LintSucceeded;
    }

    // stdio is blocked by LineWriter, use a BufWriter to reduce syscalls.
    // See `https://github.com/rust-lang/rust/issues/60673`.
    let mut stdout = BufWriter::new(std::io::stdout());
    let mut stderr = BufWriter::new(std::io::stderr());

    let mut cli_runner = CliRunner::new(command, external_linter);
    #[cfg(feature = "napi")]
    {
        cli_runner = cli_runner.with_config_loader(js_config_loader);
    }

    cli_runner.run(&mut stdout, &mut stderr)
}

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
pub use crate::js_plugins::{
    attach_plugin_thread_worker,
    parse::{commit_buffer, create_buffer, parse_raw_sync},
};

/// Returns `true` if raw transfer is supported on this platform.
#[napi]
pub fn raw_transfer_supported(env: Env) -> bool {
    oxc_napi::raw_transfer_supported(env)
}
