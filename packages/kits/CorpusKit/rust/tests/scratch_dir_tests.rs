// codechi:test zut
//! Each scratch guard names a distinct directory under the system temp directory.

use crate::scratch;
use scratch::ScratchDir;

#[test]
fn each_guard_names_its_own_directory_under_the_temp_dir() {
    let first = ScratchDir::new("unique");
    let second = ScratchDir::new("unique");
    assert_ne!(first.path(), second.path());
    assert_eq!(first.path().parent(), Some(std::env::temp_dir().as_path()));
}
