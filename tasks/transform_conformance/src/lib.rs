#![expect(clippy::print_stdout)]

mod constants;
mod driver;
mod esbuild;
mod exec;
mod test_case;

use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

use constants::PLUGINS;
use indexmap::IndexMap;
use oxc_tasks_common::{Snapshot, normalize_path, project_root};
use test_case::{TestCase, TestCaseKind};
use walkdir::WalkDir;

#[test]
#[cfg(any(coverage, coverage_nightly))]
fn test() {
    TestRunner::new(TestRunnerOptions::default()).run();
}

#[derive(Default, Clone)]
pub struct TestRunnerOptions {
    pub debug: bool,
    pub filter: Option<String>,
    pub exec: bool,
    /// If it's true, will override the output of mismatch test cases,
    /// and write it down to `overrides` folder
    pub r#override: bool,
}

impl TestRunnerOptions {
    fn should_update_snapshots(&self) -> bool {
        self.filter.is_none()
    }
}

/// The test runner which walks the babel repository and searches for transformation tests.
pub struct TestRunner {
    options: TestRunnerOptions,
    snapshot: Snapshot,
}

fn babel_root() -> PathBuf {
    project_root().join("tasks").join("coverage").join("babel")
}

fn packages_root() -> PathBuf {
    babel_root().join("packages")
}

fn conformance_root() -> PathBuf {
    project_root().join("tasks").join("transform_conformance")
}

fn snap_root() -> PathBuf {
    conformance_root().join("snapshots")
}

fn override_root() -> PathBuf {
    conformance_root().join("overrides")
}

fn oxc_test_root() -> PathBuf {
    conformance_root().join("tests")
}

fn fixture_root() -> PathBuf {
    conformance_root().join("fixtures")
}

fn expanded_test_root() -> PathBuf {
    fixture_root().join("sources")
}

impl TestRunner {
    pub fn new(options: TestRunnerOptions) -> Self {
        let snapshot = Snapshot::new(&babel_root(), /* show_commit */ true);
        Self { options, snapshot }
    }

    /// # Panics
    pub fn run(self) {
        for (root, name) in &[(packages_root(), "babel"), (oxc_test_root(), "oxc")] {
            let snapshot = format!("{name}.snap.md");
            let exec_snapshot = format!("{name}_exec.snap.md");
            let fixture_root = fixture_root().join(name);
            if self.options.exec {
                if fixture_root.try_exists().unwrap() {
                    fs::remove_dir_all(&fixture_root).unwrap();
                }
                fs::create_dir_all(&fixture_root).unwrap();
            }
            let transform_paths = Self::generate_test_cases(root, &self.options);
            self.generate_snapshot(root, &snap_root().join(snapshot), transform_paths);
            if self.options.exec {
                if *name == "oxc" {
                    esbuild::run(&self.options);
                }
                self.run_vitest(&format!("./fixtures/{name}"), &snap_root().join(exec_snapshot));
            }
        }
    }

    fn generate_test_cases(
        root: &Path,
        options: &TestRunnerOptions,
    ) -> IndexMap<String, Vec<TestCase>> {
        let cwd = root.parent().unwrap_or(root);
        // use `IndexMap` to keep the order of the test cases the same in insert order.
        let mut transform_files = IndexMap::<String, Vec<TestCase>>::new();

        for case in PLUGINS {
            let root = root.join(case).join("test/fixtures");

            if !root.try_exists().unwrap() {
                continue;
            }
            let mut cases = WalkDir::new(root)
                .into_iter()
                .map(Result::unwrap)
                .filter(|e| e.file_type().is_file())
                .filter(|e| {
                    options
                        .filter
                        .as_ref()
                        .is_none_or(|filter| e.path().to_string_lossy().contains(filter))
                })
                .filter_map(|e| TestCase::new(cwd, e.path()))
                .filter(|test_case| !test_case.skip_test_case())
                .map(|mut case| {
                    case.test(options);
                    case
                })
                .collect::<Vec<_>>();

            cases.sort_unstable_by(|a, b| a.path.cmp(&b.path));

            let transform_cases = cases
                .into_iter()
                .filter(|case| case.kind == TestCaseKind::Conformance)
                .collect::<Vec<_>>();
            if !transform_cases.is_empty() {
                transform_files.insert((*case).to_string(), transform_cases);
            }
        }

        transform_files
    }

    fn generate_snapshot(&self, root: &Path, dest: &Path, paths: IndexMap<String, Vec<TestCase>>) {
        let mut snapshot = String::new();
        let mut total = 0;
        let mut all_passed = vec![];
        let mut all_passed_count = 0;

        for (case, test_cases) in paths {
            let case_root = root.join(&case).join("test/fixtures");
            let num_of_tests = test_cases.len();
            total += num_of_tests;

            // `--override` option will override the output of test cases
            // and write it down to `../overrides` folder.
            for test_case in &test_cases {
                if self.options.r#override {
                    test_case.write_override_output();
                }
            }

            // Run the test
            let (passed, failed): (Vec<TestCase>, Vec<TestCase>) =
                test_cases.into_iter().partition(|test_case| test_case.errors.is_empty());
            all_passed_count += passed.len();

            // Snapshot
            if failed.is_empty() {
                all_passed.push(case);
            } else {
                writeln!(snapshot, "# {case} ({}/{})", passed.len(), num_of_tests).unwrap();
                for test_case in failed {
                    snapshot.push_str("* ");
                    snapshot.push_str(&normalize_path(
                        test_case.path.strip_prefix(&case_root).unwrap(),
                    ));
                    let errors = test_case.errors;
                    if !errors.is_empty() {
                        snapshot.push('\n');
                        for error in errors {
                            snapshot.push_str(&error.message);
                            snapshot.push('\n');
                        }
                        snapshot.push('\n');
                    }
                }
                snapshot.push('\n');
            }
        }

        if self.options.should_update_snapshots() {
            assert!(total > 0, "No transform fixtures found in {}", root.display());
            let all_passed =
                all_passed.into_iter().map(|s| format!("* {s}")).collect::<Vec<_>>().join("\n");
            let snapshot = format!(
                "Passed: {all_passed_count}/{total}\n\n# All Passed:\n{all_passed}\n\n\n{snapshot}"
            );
            self.snapshot.save(dest, &snapshot);
        }
    }
}
