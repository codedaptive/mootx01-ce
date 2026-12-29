//! Shared checks for the orphan-guard tests: the guard text, refusals, listings, file states.

use std::collections::BTreeSet;
use std::path::Path;

/// The guard's error text for `path`, taken from the published guard itself. A
/// refusal case first checks that the guard refuses this path, so the expected
/// text always belongs to a real orphan.
pub(super) fn guard_text(path: &Path) -> String {
    estate_encryption::check_pre_encryption_orphan(path)
        .expect_err("precondition: the published guard refuses this path")
        .to_string()
}

/// Assert that an entry point's refusal text carries the published guard text and
/// names the aside path. `expected` is the guard's text for the path, taken before
/// the entry point ran; `entry` names the entry point in the failure message.
pub(super) fn assert_guard_refusal(err: &str, expected: &str, aside: &Path, entry: &str) {
    assert!(
        err.contains(expected),
        "{entry} must refuse with the published guard text.\n  expected to contain: {expected}\n  got: {err}"
    );
    assert!(
        err.contains(&aside.display().to_string()),
        "{entry}'s refusal must name the aside {aside:?}, got: {err}"
    );
}

/// Assert that nothing exists at `path`. `symlink_metadata` is used, so a dangling
/// link at the path also counts as present.
pub(super) fn assert_absent(path: &Path) {
    assert!(
        std::fs::symlink_metadata(path).is_err(),
        "a refused call must not create {path:?}, but it exists"
    );
}

/// The entry names in `dir`.
pub(super) fn listing(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("list {dir:?}: {e}"))
        .map(|entry| entry.expect("directory entry").file_name().to_string_lossy().into_owned())
        .collect()
}

/// Assert that `dir` holds exactly `names`: the refusal wrote nothing into it.
pub(super) fn assert_listing(dir: &Path, names: &[&str]) {
    let want: BTreeSet<String> = names.iter().map(|n| n.to_string()).collect();
    assert_eq!(listing(dir), want, "the refusal must leave the directory listing unchanged");
}

/// Assert that `path` classifies as `expected`. The zero-length vectors use it to
/// show which arm of `decide_file_key` they reach: `Empty` for a lone zero-length
/// file, `Ciphertext` when a sibling holds data.
pub(super) fn assert_state(path: &Path, expected: estate_encryption::EstateFileState) {
    assert_eq!(
        estate_encryption::detect_estate_file_state(path),
        expected,
        "precondition: {path:?} classifies as {expected:?}"
    );
}

/// Assert that a refused call left a zero-length canonical file and its aside as
/// they were: the canonical file is still zero bytes, and the aside still holds the
/// bytes `plant_aside` wrote. The canonical file exists before the call, so
/// `assert_absent` does not cover it.
pub(super) fn assert_empty_and_aside_untouched(canonical: &Path, aside: &Path) {
    let len = std::fs::symlink_metadata(canonical)
        .unwrap_or_else(|e| panic!("stat {canonical:?}: {e}"))
        .len();
    assert_eq!(len, 0, "a refused call must leave {canonical:?} zero bytes");
    let bytes = std::fs::read(aside).unwrap_or_else(|e| panic!("read {aside:?}: {e}"));
    assert_eq!(bytes, b"orphan", "a refused call must leave the aside {aside:?} unaltered");
}
