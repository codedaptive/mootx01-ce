// CanonicalDirectory: the comparison form of a directory path, and the
// same-directory rule over two forms.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::names_are_case_insensitive::names_are_case_insensitive;
use super::normalize;
use super::resolve_existing_prefix::resolve_existing_prefix;

/// The comparison form of a directory path (`canonical`): the longest prefix
/// that exists, canonicalised, and the components after it that do not exist,
/// as given.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct CanonicalDirectory {
    /// The longest existing prefix through `fs::canonicalize` (realpath(3)):
    /// symbolic links resolved and, on macOS, each name in its on-disk case.
    existing: PathBuf,
    /// The absent components after `existing`, in order, spelled as typed.
    tail: Vec<std::ffi::OsString>,
}

pub(super) fn canonical(path: &Path) -> CanonicalDirectory {
    let absolute = match std::env::current_dir() {
        Ok(working) if path.is_relative() => working.join(path),
        _ => path.to_path_buf(),
    };
    let normalized = normalize(&absolute);
    match resolve_existing_prefix(&normalized) {
        Some((existing, tail)) => CanonicalDirectory { existing, tail },
        None => CanonicalDirectory { existing: normalized, tail: Vec::new() },
    }
}

/// Whether two canonical forms (`canonical`) name the same directory. Equal
/// forms are the same directory. Otherwise they are the same only when the existing
/// prefixes are equal, the absent tails have the same length and differ only
/// in the case of ASCII letters (per component, byte for byte otherwise), the
/// first tail component is truly absent rather than a dangling symbolic link,
/// and the existing prefix's directory looks names up case-insensitively
/// (`names_are_case_insensitive`). The existing prefix already carries the
/// on-disk case, so only the absent tail, which the filesystem cannot spell
/// for us, needs the case rule. The fold is ASCII only because the probe
/// proves only ASCII folding; a volume's folding of other letters (`İ`, `ß`,
/// final sigma) need not match any lowercasing, so a non-ASCII case variant
/// compares exactly. A dangling link leads to another directory whose case
/// rule the prefix's directory does not tell, so the tail behind one compares
/// exactly.
pub(super) fn same_directory(a: &CanonicalDirectory, b: &CanonicalDirectory) -> bool {
    if a == b {
        return true;
    }
    if a.existing != b.existing || a.tail.len() != b.tail.len() || a.tail.is_empty() {
        return false;
    }
    let differ_only_in_ascii_case = a
        .tail
        .iter()
        .zip(&b.tail)
        .all(|(x, y)| x.as_encoded_bytes().eq_ignore_ascii_case(y.as_encoded_bytes()));
    if !differ_only_in_ascii_case {
        return false;
    }
    // `symlink_metadata` does not follow a final link: a result means a
    // dangling link sits where the tail begins.
    if [&a.tail[0], &b.tail[0]].iter().any(|name| fs::symlink_metadata(a.existing.join(name)).is_ok()) {
        return false;
    }
    names_are_case_insensitive(&a.existing)
}
