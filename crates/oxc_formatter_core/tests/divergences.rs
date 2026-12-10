//! `DIVERGENCES.md` entry format and `DIVERGENCES.md#<slug>` references,
//! as `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences" defines them.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const REASONS: [&str; 5] = ["semantics", "invariant", "uniform-rule", "cost", "style-hold"];
const ANCHOR: &str = "DIVERGENCES.md#";

/// The dirs owning a `DIVERGENCES.md` (or able to refer to one), repo-relative.
fn owner_dirs(root: &Path) -> Vec<String> {
    let mut dirs: Vec<String> = fs::read_dir(root.join("crates"))
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.starts_with("oxc_formatter").then(|| format!("crates/{name}"))
        })
        .collect();
    dirs.push("apps/oxfmt".to_string());
    dirs
}

/// Checks the entries of the `DIVERGENCES.md` at `file` (repo-relative, in `dir`), returning its slugs.
fn check_entries(
    root: &Path,
    dir: &str,
    file: &str,
    text: &str,
    errors: &mut Vec<String>,
) -> BTreeSet<String> {
    if !text.lines().nth(2).is_some_and(|l| l.contains("FORMATTER_POLICY.md")) {
        errors.push(format!("{file}: the third line must refer to FORMATTER_POLICY.md"));
    }
    // Entries as `(slug, lines)`; a `## ` inside a fenced example is content
    let mut entries: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
        }
        match line.strip_prefix("## ") {
            Some(slug) if !fenced => entries.push((slug.trim(), Vec::new())),
            _ => {
                if let Some((_, lines)) = entries.last_mut() {
                    lines.push(line);
                }
            }
        }
    }
    let mut slugs = BTreeSet::new();
    for (slug, lines) in entries {
        let at = format!("{file}#{slug}");
        if !slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            errors.push(format!("{at}: a slug is lowercase, digits and `-`"));
        }
        if !slugs.insert(slug.to_string()) {
            errors.push(format!("{at}: duplicated slug"));
        }
        let field = |name: &str| lines.iter().find_map(|l| l.strip_prefix(name));
        match field("- Why: ") {
            None => errors.push(format!("{at}: no `- Why:`")),
            Some(why) => {
                let reason = why.trim_start_matches('`').split([' ', '(', '`']).next().unwrap();
                if !REASONS.contains(&reason) {
                    errors.push(format!(
                        "{at}: `Why:` starts with `{reason}`, not one of {REASONS:?}"
                    ));
                }
            }
        }
        match field("- Pin: ") {
            None => errors.push(format!("{at}: no `- Pin:`")),
            // Every backticked path, relative to the `DIVERGENCES.md`
            Some(pin) => {
                for path in pin.split('`').skip(1).step_by(2) {
                    if !root.join(dir).join(path).exists() {
                        errors.push(format!("{at}: `Pin:` path `{path}` does not exist"));
                    }
                }
            }
        }
    }
    slugs
}

/// Checks every `DIVERGENCES.md#<slug>` under `dir`: bare, it is `dir`'s own file, otherwise a repo-relative path.
fn check_references(
    root: &Path,
    dir: &str,
    slugs: &BTreeMap<String, BTreeSet<String>>,
    errors: &mut Vec<String>,
) {
    // `.gitignore`d trees (downloads, builds) hold no references of ours
    let walk = ignore::WalkBuilder::new(root.join(dir)).require_git(false).build();
    for entry in walk {
        let path = entry.unwrap().into_path();
        // Changelogs are history, their references may be gone
        if path.ends_with("CHANGELOG.md") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let at = path.strip_prefix(root).unwrap().display();
        for (i, _) in text.match_indices(ANCHOR) {
            let rest = &text[i + ANCHOR.len()..];
            let slug = &rest[..rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .unwrap_or(rest.len())];
            // `DIVERGENCES.md#<slug>` is the form itself, no reference
            if slug.is_empty() {
                continue;
            }
            let prefix = &text[..i];
            let start = prefix
                .rfind(|c: char| !(c.is_ascii_alphanumeric() || "_-./".contains(c)))
                .map_or(0, |i| i + 1);
            let target = match &prefix[start..] {
                "" => format!("{dir}/DIVERGENCES.md"),
                p if p.starts_with("crates/") || p.starts_with("apps/") => {
                    format!("{p}DIVERGENCES.md")
                }
                p => {
                    errors.push(format!(
                        "{at}: `{p}DIVERGENCES.md#{slug}`: write a repo-relative path"
                    ));
                    continue;
                }
            };
            if !slugs.get(&target).is_some_and(|s| s.contains(slug)) {
                errors.push(format!("{at}: `{target}` has no entry `{slug}`"));
            }
        }
    }
}

#[test]
fn divergences() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut errors = Vec::new();
    let mut slugs = BTreeMap::new();
    let dirs = owner_dirs(root);
    for dir in &dirs {
        let file = format!("{dir}/DIVERGENCES.md");
        if let Ok(text) = fs::read_to_string(root.join(&file)) {
            let entries = check_entries(root, dir, &file, &text, &mut errors);
            slugs.insert(file, entries);
        }
    }
    for dir in &dirs {
        check_references(root, dir, &slugs, &mut errors);
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}
