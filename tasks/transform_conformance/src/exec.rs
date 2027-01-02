use std::{fs, path::Path, process::Command};

use crate::{TestRunner, conformance_root};

impl TestRunner {
    #[expect(clippy::print_stderr)]
    pub(crate) fn run_vitest(&self, dir: &str, dest: &Path) {
        let root = conformance_root();
        let expected = fs::read_dir(root.join(dir))
            .unwrap()
            .map(Result::unwrap)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".test.js"))
            .count();
        if expected == 0 {
            assert!(self.options.filter.is_some(), "No execution fixtures generated for {dir}");
            return;
        }

        let output = Command::new("node")
            .current_dir(root)
            .env("NO_COLOR", "1")
            .args([
                "--run",
                "vitest",
                "--",
                "run",
                "--reporter=./reporter.ts",
                "--exclude=\"\"",
                "--no-color",
                dir,
            ])
            .output()
            .unwrap();
        if !output.stderr.is_empty() {
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
        }
        let report = String::from_utf8(output.stdout).unwrap();
        // Vitest exits with 1 for known fixture failures as well as startup errors.
        let status = output.status.code().expect("Vitest terminated by signal");
        let report =
            report.strip_suffix(&format!("OXC_EXEC_END {expected} {status}\n")).unwrap_or_else(
                || panic!("Incomplete Vitest run for {dir}: {}\n{report}", output.status),
            );
        if self.options.should_update_snapshots() {
            self.snapshot.save(dest, report);
        } else {
            print!("{report}");
        }
    }
}
