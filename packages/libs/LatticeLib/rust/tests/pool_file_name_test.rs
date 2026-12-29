// codechi:test zit
//! Pool submission file names: `pool_<13-digit epoch ms>_<8 lowercase hex>.json`.
//!
//! The millisecond field comes from the injected `now` clock and is clamped to
//! [0, 9999999999999]: a clock before the epoch gives 0, and a far-future clock
//! gives the largest 13-digit value. The fixed width keeps names sorting by wall
//! time, which the reducer relies on. The 8-hex suffix is random per call, so two
//! submissions at the same clock reading land in two files.
//!
//! The shape is checked by hand (no regex crate): the `pool_` prefix, 13 ASCII
//! digits, `_`, 8 bytes in `[0-9a-f]`, then `.json`, and nothing after it. The six
//! vectors are the cross-port contract: the Swift port must pin the same values.

use lattice_lib::{local_dir_submitter, PoolEntry, PoolSubmission};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

/// Removes the wrapped directory when dropped, so a failing assertion still
/// cleans up. Bind it to a named local (`_tmp`, not `_`) so it lives to the end
/// of the test.
struct TempDir(PathBuf);

impl TempDir {
    /// A fresh absolute path under the system temp dir that does not exist yet
    /// (the submitter creates it on first write). The name carries the process
    /// id and a per-process counter, so parallel test threads and concurrent
    /// test processes never share one.
    fn new(tag: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "lattice_pool_file_name_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        TempDir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A one-entry submission. The file name does not depend on the payload, so
/// the contents only need to be a valid submission.
fn one_entry_submission() -> PoolSubmission {
    PoolSubmission::new(
        "1.0.0",
        "other",
        "test",
        vec![PoolEntry::new("zorblax", "NOUN")],
    )
}

/// The file names left in `dir`, sorted. Fails the test if `dir` was not created.
fn file_names_in(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| {
        panic!("pool dir {dir:?} must exist after a submission: {e}")
    });
    let mut names: Vec<String> = entries
        .map(|entry| {
            entry
                .expect("directory entry must read")
                .file_name()
                .into_string()
                .expect("pool file names are ASCII")
        })
        .collect();
    names.sort();
    names
}

/// Checks one file name by hand against `pool_<13 digits>_<8 hex>.json`.
/// The whole name is 32 bytes: 5 (`pool_`) + 13 + 1 (`_`) + 8 + 5 (`.json`).
/// Every byte is checked as ASCII before the slice below, so `name[5..18]`
/// cannot land inside a multi-byte character.
/// `expected_ms` is the 13-digit millisecond field the vector pins.
fn assert_pool_file_name(name: &str, expected_ms: &str) {
    let b = name.as_bytes();
    assert_eq!(
        b.len(),
        32,
        "{name:?} must be 32 bytes: pool_ + 13 digits + _ + 8 hex + .json"
    );
    assert_eq!(&b[0..5], b"pool_", "{name:?} must start with pool_");
    assert!(
        b[5..18].iter().all(u8::is_ascii_digit),
        "{name:?} must carry 13 ASCII digits after pool_"
    );
    assert_eq!(b[18], b'_', "{name:?} must put _ after the 13 digits");
    assert!(
        b[19..27]
            .iter()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)),
        "{name:?} must end its stem with 8 lowercase hex digits"
    );
    assert_eq!(&b[27..32], b".json", "{name:?} must end in .json");
    assert_eq!(expected_ms.len(), 13, "vector bug: expected_ms must be 13 digits");
    assert_eq!(
        &name[5..18],
        expected_ms,
        "{name:?} must carry the clamped epoch ms {expected_ms}"
    );
}

/// Vector 1: 1_700_000_000_500 ms after the epoch keeps all 13 digits, including
/// the half second. One submission leaves exactly one file, named for that clock.
#[test]
fn pool_name_fractional_second() {
    let tmp = TempDir::new("v1");
    let now = UNIX_EPOCH + Duration::from_millis(1_700_000_000_500);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        1,
        "one submission must leave exactly one file, got {names:?}"
    );
    assert_pool_file_name(&names[0], "1700000000500");
}

/// Vector 2: one second after the epoch is 1000 ms, zero-padded on the left to
/// 13 digits.
#[test]
fn pool_name_whole_second_is_zero_padded() {
    let tmp = TempDir::new("v2");
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        1,
        "one submission must leave exactly one file, got {names:?}"
    );
    assert_pool_file_name(&names[0], "0000000001000");
}

/// Vector 3: a clock one second before the epoch clamps to 0. It must not wrap
/// to a huge value or produce a minus sign in the name.
#[test]
fn pool_name_pre_epoch_clamps_to_zero() {
    let tmp = TempDir::new("v3");
    let now = UNIX_EPOCH - Duration::from_secs(1);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        1,
        "one submission must leave exactly one file, got {names:?}"
    );
    assert_pool_file_name(&names[0], "0000000000000");
}

/// Vector 4: 20_000_000_000 s is 2 x 10^13 ms, which needs 14 digits. The name
/// clamps to the largest 13-digit value, 9999999999999, so the width never grows.
#[test]
fn pool_name_far_future_clamps_to_ceiling() {
    let tmp = TempDir::new("v4");
    let now = UNIX_EPOCH + Duration::from_secs(20_000_000_000);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        1,
        "one submission must leave exactly one file, got {names:?}"
    );
    assert_pool_file_name(&names[0], "9999999999999");
}

/// Vector 5: two submissions at the same clock reading must not share a file.
/// The suffix is random per call, so the second write lands beside the first.
#[test]
fn pool_name_same_now_twice_is_distinct() {
    let tmp = TempDir::new("v5");
    let now = UNIX_EPOCH + Duration::from_millis(1_700_000_000_500);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        2,
        "two submissions must leave two files, got {names:?}"
    );
    for name in &names {
        assert_pool_file_name(name, "1700000000500");
    }
    assert_ne!(
        names[0], names[1],
        "the 8-hex suffix must differ between calls with the same clock"
    );
}

/// Vector 6: 1_000_900 microseconds is 1000.9 ms, floored to 1000 rather
/// than rounded up to 1001 in the filename.
#[test]
fn pool_name_sub_millisecond_fraction_floors() {
    let tmp = TempDir::new("v6");
    let now = UNIX_EPOCH + Duration::from_micros(1_000_900);
    let submit = local_dir_submitter(tmp.path().to_path_buf(), move || now);
    submit(one_entry_submission());
    let names = file_names_in(tmp.path());
    assert_eq!(
        names.len(),
        1,
        "one submission must leave exactly one file, got {names:?}"
    );
    assert_pool_file_name(&names[0], "0000000001000");
}
