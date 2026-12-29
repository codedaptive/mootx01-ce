//! Fixtures for the client registry tests: a scratch home.

use crate::test_support::ScratchDir;

pub(super) fn tmp_home(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-clients-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}
