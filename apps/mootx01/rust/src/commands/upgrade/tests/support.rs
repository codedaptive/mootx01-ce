use crate::test_support::ScratchDir;

/// A fresh, empty home root for one test. The guard owns the root and cleans
/// it up when the caller's binding drops, on a pass and on a panic.
pub(super) fn tmp_home(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-upgrade-rematerialize-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A fresh, empty home root for one Codex test. The guard owns the root and
/// cleans it up when the caller's binding drops, on a pass and on a panic.
pub(super) fn tmp_codex_home(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-upgrade-codex-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}
