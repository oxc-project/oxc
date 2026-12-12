use std::{path::Path, process::Command};

use crate::{TestRunner, conformance_root};

impl TestRunner {
    #[expect(clippy::print_stderr)]
    pub(crate) fn run_vitest(&self, dir: &str, dest: &Path) {
        let version = String::from("node: ")
            + &String::from_utf8(Command::new("node").arg("--version").output().unwrap().stdout)
                .unwrap();
        let output = Command::new("node")
            .current_dir(conformance_root())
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
        let content = if output.stdout.is_empty() {
            output.stderr
        } else {
            if !output.stderr.is_empty() {
                eprint!("{}", String::from_utf8_lossy(&output.stderr));
            }
            output.stdout
        };
        let output = String::from_utf8(content).unwrap();
        let output = version + &output;
        if self.options.should_update_snapshots() {
            self.snapshot.save(dest, &output);
        } else {
            print!("{output}");
        }
    }
}
