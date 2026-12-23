use std::path::{Path, PathBuf};

use fast_glob::glob_match;

use crate::validate_glob_pattern;

/// A glob pattern given as a CLI path argument.
///
/// Uses `fast_glob::glob_match` instead of `ignore::Overrides` because
/// overrides have the highest priority in the `ignore` crate and would bypass `.gitignore` rules.
#[derive(Debug, Clone)]
pub struct PathGlob {
    base: PathBuf,
    pattern: String,
}

impl PathGlob {
    /// Returns `None` when `arg` is a concrete path.
    ///
    /// # Errors
    /// Returns an error when `arg` is an invalid glob pattern.
    pub fn new(arg: &str, cwd: &Path) -> Result<Option<Self>, String> {
        let stripped = strip_dot_slash(arg);
        if !is_glob_pattern(stripped, cwd) {
            return Ok(None);
        }
        validate_glob_pattern(stripped)?;
        let (base, mut pattern) = split_glob_base(cwd, arg);
        // A leading `!` is part of the file name here, as in `./!foo*.js`.
        // Without the escape, `glob_match` would match every other file.
        if pattern.starts_with('!') {
            pattern.insert(0, '\\');
        }
        Ok(Some(Self { base, pattern }))
    }

    /// The directory that paths are matched relative to.
    pub fn base(&self) -> &Path {
        &self.base
    }

    pub fn matches(&self, path: &Path) -> bool {
        path.strip_prefix(&self.base).is_ok_and(|relative| {
            glob_match(&self.pattern, relative.as_os_str().as_encoded_bytes())
        })
    }
}

/// Normalize `./` prefix (and any consecutive slashes, e.g. `.//src/app.js`)
pub fn strip_dot_slash(arg: &str) -> &str {
    arg.strip_prefix("./").map_or(arg, |stripped| stripped.trim_start_matches('/'))
}

/// Check if a path string looks like a glob pattern.
/// Glob-like characters are also valid path characters on some environments.
/// If the path actually exists on disk, it is treated as a concrete path.
/// e.g. `{config}.js`, `[id].tsx`
fn is_glob_pattern(s: &str, cwd: &Path) -> bool {
    has_glob_chars(s) && !cwd.join(s).exists()
}

fn has_glob_chars(s: &str) -> bool {
    s.contains(['*', '?', '[', '{'])
}

/// Split a glob pattern into the directory to walk and the pattern to match paths relative to it.
/// - Relative patterns are matched from `cwd`.
///   Patterns without `/` are prefixed with `**/` to match at any depth (gitignore/prettier semantics).
///   e.g. `*.js` → (`cwd`, `**/*.js`), `./*.js` → (`cwd`, `*.js`), `foo/**/*.js` stays as-is
/// - Absolute patterns are matched from their leading components without glob characters.
///   e.g. `/a/b/*.js` → (`/a/b`, `*.js`)
fn split_glob_base(cwd: &Path, pattern: &str) -> (PathBuf, String) {
    let path = Path::new(pattern);
    if !path.is_absolute() {
        let pattern = if pattern.contains('/') {
            strip_dot_slash(pattern).to_string()
        } else {
            format!("**/{pattern}")
        };
        return (cwd.to_path_buf(), pattern);
    }

    let mut base = PathBuf::new();
    let mut rest = vec![];
    for component in path.components() {
        let s = component.as_os_str().to_string_lossy();
        if rest.is_empty() && !has_glob_chars(&s) {
            base.push(component);
        } else {
            rest.push(s);
        }
    }
    (base, rest.join("/"))
}
