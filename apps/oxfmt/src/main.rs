use oxfmt::cli::{CliRunResult, WalkRunner, format_command, init_rayon, init_tracing};

// Pure Rust CLI entry point.
// This CLI only supports the basic `Cli` mode.
// For full featured JS CLI entry point, see `run_cli()` exported by `main_napi.rs`.

// The CLI path is synchronous (Rayon-based), so no Tokio runtime is started.
fn main() -> CliRunResult {
    let command = format_command().run();

    init_tracing();
    init_rayon(command.runtime_options.threads);
    WalkRunner::new(command).run()
}
