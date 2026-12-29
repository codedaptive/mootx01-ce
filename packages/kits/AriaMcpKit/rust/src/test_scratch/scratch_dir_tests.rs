// codechi:test rit
//! Tests that a `ScratchDir` removes its tree when it drops, on a pass and on a panic.
use super::ScratchDir;

/// A tree built under the guard is gone once the guard drops normally.
#[test]
fn drop_on_pass_removes_the_tree() {
    let recorded;
    {
        let scratch = ScratchDir::new("scratch-gate-pass");
        std::fs::create_dir_all(scratch.join("nested")).unwrap();
        std::fs::write(scratch.join("nested/file"), b"x").unwrap();
        recorded = scratch.path().to_path_buf();
        assert!(recorded.join("nested/file").exists());
    }
    assert!(!recorded.exists(), "the guard left {}", recorded.display());
}

/// A panic unwinds through the guard, so the tree is still removed.
#[test]
fn drop_on_panic_removes_the_tree() {
    let mut recorded = None;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let scratch = ScratchDir::new("scratch-gate-panic");
        std::fs::create_dir_all(scratch.join("nested")).unwrap();
        std::fs::write(scratch.join("nested/file"), b"x").unwrap();
        recorded = Some(scratch.path().to_path_buf());
        panic!("deliberate panic: the guard must unwind and remove the tree");
    }));
    assert!(outcome.is_err(), "the closure was meant to panic");
    let path = recorded.expect("the closure recorded its root before it panicked");
    assert!(!path.exists(), "the guard left {}", path.display());
}
