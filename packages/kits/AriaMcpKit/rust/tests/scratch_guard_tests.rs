// codechi:test rit
//! Gate for the shared scratch guard in `tests/scratch/mod.rs`.
//!
//! Every integration test relies on `ScratchDir` to leave nothing behind, including
//! when an assertion panics. These tests pin that: a normal drop removes the
//! directory and its contents, and a drop during unwinding does too. They fail if
//! the guard's `Drop` stops removing the directory.

use crate::scratch;
use scratch::ScratchDir;

use std::path::PathBuf;

#[test]
fn scratch_dir_is_removed_when_the_guard_drops_normally() {
    let path: PathBuf;
    {
        let scratch = ScratchDir::new("scratch-guard-pass");
        std::fs::create_dir_all(scratch.join("sub")).expect("nested directory inside the guard");
        std::fs::write(scratch.join("sub").join("estate.sqlite-wal"), b"x")
            .expect("write inside the guard");
        path = scratch.path().to_path_buf();
        assert!(path.join("sub").join("estate.sqlite-wal").exists(), "precondition: the file exists");
    }
    assert!(
        !path.exists(),
        "a normally dropped guard must remove its directory and contents: {}",
        path.display()
    );
}

#[test]
fn scratch_dir_is_removed_when_a_panic_unwinds_through_the_guard() {
    let mut recorded: Option<PathBuf> = None;
    // The panic below is deliberate: it stands in for a failed assertion inside a
    // test body. catch_unwind contains it so this test can check the cleanup.
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let scratch = ScratchDir::new("scratch-guard-panic");
        std::fs::write(scratch.join("estate.sqlite"), b"x").expect("write inside the guard");
        recorded = Some(scratch.path().to_path_buf());
        panic!("simulated failed assertion");
    }));
    assert!(outcome.is_err(), "the closure must have panicked");
    let path = recorded.expect("the closure recorded its scratch path before panicking");
    assert!(
        !path.exists(),
        "a guard unwound by a panic must still remove its directory: {}",
        path.display()
    );
}

#[test]
fn scratch_dir_new_in_places_the_directory_under_the_given_root() {
    let root = ScratchDir::new("scratch-guard-root");
    let inner = ScratchDir::new_in(root.path(), "scratch-guard-inner");
    assert_eq!(
        inner.path().parent(),
        Some(root.path()),
        "new_in must create the directory directly under the root"
    );
    assert!(inner.path().is_dir(), "new_in must create the directory");
}
