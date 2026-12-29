// codechi:test rit
use super::{frozen_missing_estate_refusal, EstatePosture, FROZEN_SQLITE_FIRST_RUN_REFUSED};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// A fresh empty directory under the system temp directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir()
            .join(format!("aria-mcp-frozen-missing-{}-{sequence}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("create scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn frozen_with_absent_estate_is_refused() {
    let scratch = Scratch::new();
    let database = scratch.0.join("absent.sqlite3");
    assert_eq!(
        frozen_missing_estate_refusal(EstatePosture::Frozen, &database),
        Some(FROZEN_SQLITE_FIRST_RUN_REFUSED)
    );
}

#[test]
fn frozen_with_zero_length_estate_is_refused() {
    let scratch = Scratch::new();
    let database = scratch.0.join("empty.sqlite3");
    std::fs::write(&database, b"").expect("write empty estate file");
    assert_eq!(
        frozen_missing_estate_refusal(EstatePosture::Frozen, &database),
        Some(FROZEN_SQLITE_FIRST_RUN_REFUSED)
    );
}

#[test]
fn frozen_with_non_empty_estate_is_not_refused() {
    let scratch = Scratch::new();
    let database = scratch.0.join("present.sqlite3");
    std::fs::write(&database, b"x").expect("write non-empty estate file");
    assert_eq!(frozen_missing_estate_refusal(EstatePosture::Frozen, &database), None);
}

#[test]
fn live_with_absent_estate_is_not_refused() {
    let scratch = Scratch::new();
    let database = scratch.0.join("absent.sqlite3");
    assert_eq!(frozen_missing_estate_refusal(EstatePosture::Live, &database), None);
}
