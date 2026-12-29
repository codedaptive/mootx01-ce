// Scanning and comparison helpers for the fixture parity list.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Returns the names declared by public constants in the given Rust sources.
pub(crate) fn declared_consts(sources: &[String]) -> BTreeSet<String> {
    const_names(sources).map(str::to_string).collect()
}

/// Every name a `pub const` line declares, once per declaration. Comment lines
/// and `pub const fn` items are skipped.
fn const_names(sources: &[String]) -> impl Iterator<Item = &str> {
    sources
        .iter()
        .flat_map(|source| source.lines())
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .filter_map(|line| line.strip_prefix("pub const "))
        .filter(|rest| !rest.starts_with("fn "))
        .filter_map(|rest| rest.split(|ch: char| ch == ':' || ch.is_whitespace()).next())
        .filter(|name| !name.is_empty())
}

/// Returns the sorted names declared by more than one public constant.
pub(crate) fn duplicate_consts(sources: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let repeated: BTreeSet<&str> = const_names(sources).filter(|name| !seen.insert(*name)).collect();
    repeated.into_iter().map(str::to_string).collect()
}

/// Returns sorted unlisted declarations and undeclared listed names, respectively.
pub(crate) fn gaps(declared: &BTreeSet<String>, listed: &BTreeSet<&str>) -> (Vec<String>, Vec<String>) {
    let unlisted = declared.iter().filter(|name| !listed.contains(name.as_str())).cloned().collect();
    let undeclared = listed
        .iter()
        .filter(|name| !declared.contains(**name))
        .map(|name| name.to_string())
        .collect();
    (unlisted, undeclared)
}

/// Reads Rust source files recursively beneath the given root, in path order.
pub(crate) fn rust_sources(root: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    collect_rust_paths(root, &mut paths);
    paths.sort();
    paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap_or_else(|error| panic!("reading {}: {error}", path.display())))
        .collect()
}

fn collect_rust_paths(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|error| panic!("listing {}: {error}", dir.display()));
    for entry in entries {
        let path = entry.unwrap_or_else(|error| panic!("listing {}: {error}", dir.display())).path();
        if path.is_dir() {
            collect_rust_paths(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}
