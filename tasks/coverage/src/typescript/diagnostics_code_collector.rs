use std::{fs, path::Path};

use oxc_tasks_common::Snapshot;
use rustc_hash::FxHashSet;
use walkdir::WalkDir;

use super::{BASELINES_PATH, CASES_PATH, meta::diagnostic_codes, reference_test_name};
use crate::{snap_root, workspace_root};

const TYPESCRIPT_REPO_PATH: &str = "typescript";

pub fn save_reviewed_tsc_diagnostics_codes() {
    // Collected codes are based on current TypeScript version in submodule.
    let snapshot = Snapshot::new(&workspace_root().join(TYPESCRIPT_REPO_PATH), true);

    let mut contents = vec![];
    contents.extend([
        "---".to_string(),
        "NOTE: If you are seeing this file with Git diffs, please follow the instructions below to review the changes.".to_string(),
        String::new(),
        "Q. Is it possible for `oxc_parser` to detect and report this error during static parsing?".to_string(),
        String::new(),
        "- Yes: No action required, just commit the change. (Create an issue for that will be helpful.)".to_string(),
        "- No: Please add it to the `NOT_SUPPORTED_ERROR_CODES` list in `constants.rs` with an example error message, and commit the change.".to_string(),
        "---".to_string(),
        String::new(),
    ]);

    let codes = collect_diagnostics_codes();
    contents.extend(codes.iter().map(ToString::to_string));

    snapshot.save(&snap_root().join("tsc_diagnostics_codes.snap"), &contents.join("\n"));
}

fn collect_diagnostics_codes() -> Vec<u32> {
    let root = workspace_root();
    let mut codes = FxHashSet::default();
    for suite in ["compiler", "conformance"] {
        let tests: FxHashSet<_> = files(&root.join(CASES_PATH).join(suite))
            .map(|entry| entry.path().file_stem().unwrap().to_str().unwrap().to_owned())
            .collect();

        // Each test can produce multiple baselines for different compiler options.
        for entry in files(&root.join(BASELINES_PATH).join(suite)) {
            let name = entry.file_name().to_str().unwrap();
            if name.ends_with(".errors.txt")
                && is_target_errors_text_path(name)
                && tests.contains(reference_test_name(name).unwrap())
            {
                let text = fs::read_to_string(entry.path())
                    .unwrap_or_else(|err| panic!("Cannot read {}: {err}", entry.path().display()));
                codes.extend(diagnostic_codes(&text).map(|code| code.parse::<u32>().unwrap()));
            }
        }
    }
    let mut codes: Vec<_> = codes.into_iter().collect();
    codes.sort_unstable();
    codes
}

fn files(root: &Path) -> impl Iterator<Item = walkdir::DirEntry> {
    WalkDir::new(root).into_iter().map(Result::unwrap).filter(|entry| entry.file_type().is_file())
}

// This is synced with `get_error_files()` in `meta.rs`
const SUPPORTED_VARIANTS: &[&str] = &[
    "module=",
    "target=",
    "jsx=",
    "checkjs=true",
    "strict=true",
    "preserveconstenums=",
    "usedefineforclassfields=",
    "experimentaldecorators=",
];
// If path contains variations, we want to keep specific variations only.
fn is_target_errors_text_path(errors_text_path: &str) -> bool {
    let has_variations = errors_text_path.ends_with(").errors.txt");
    if !has_variations {
        return true;
    }

    SUPPORTED_VARIANTS.iter().any(|option| errors_text_path.contains(option))
}
