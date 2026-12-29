// codechi:test zut
//! Failure-injection gates for `swap_files_in_place_with` (work order
//! ee-swap-in-place). They run on every platform: plain byte files in a temp
//! directory, no SQLite. Each test `SwapOps` delegates to `std::fs` except for
//! the calls its fields name. `FaultOps` fails every listed rename and every
//! removal of its listed path, so one test can fail several calls.
//! `CanonicalWatch` observes each rename onto the canonical path.

use super::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Distinct bytes per file, so a file in the wrong place shows in the assertions.
const ORIGINAL: &[u8] = b"plaintext original estate";
const WAL: &[u8] = b"plaintext original wal";
const SHM: &[u8] = b"plaintext original shm";
const COPY: &[u8] = b"ciphertext encrypted copy";

/// A fresh, empty directory unique to this call.
fn seam_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "ee-swap-seam-{tag}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The bytes at `path`, or `None` when nothing readable is there.
fn bytes_at(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

/// Whether any directory entry exists at `path`, a link included.
fn present(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// The `SwapFailed` detail. Any other result panics, naming what came back.
fn swap_failed_detail<T: std::fmt::Debug>(result: Result<T, MigrationError>) -> String {
    match result {
        Err(MigrationError::SwapFailed { detail }) => detail,
        other => panic!("expected SwapFailed, got {other:?}"),
    }
}

/// The files a swap starts from: the original with its two siblings, and the
/// encrypted copy beside it.
struct Estate {
    original: PathBuf,
    wal: PathBuf,
    shm: PathBuf,
    copy: PathBuf,
    aside: PathBuf,
}

impl Estate {
    /// Writes the original, its `-wal` and `-shm`, and the encrypted copy into `dir`.
    fn plant(dir: &Path) -> Estate {
        let original = dir.join("estate.sqlite");
        let wal = sibling(&original, "-wal");
        let shm = sibling(&original, "-shm");
        let copy = dir.join("estate.sqlite.encrypting");
        let aside = sibling(&original, ".pre-encryption");
        std::fs::write(&original, ORIGINAL).unwrap();
        std::fs::write(&wal, WAL).unwrap();
        std::fs::write(&shm, SHM).unwrap();
        std::fs::write(&copy, COPY).unwrap();
        Estate { original, wal, shm, copy, aside }
    }
}

/// Delegates to `std::fs`. A rename whose source and destination match an entry
/// of `renames` fails with that entry's message. Every `remove_file` of the path
/// in `remove` fails with its message. Every other call goes through unchanged.
struct FaultOps {
    renames: Vec<(PathBuf, PathBuf, &'static str)>,
    remove: Option<(PathBuf, &'static str)>,
}

impl SwapOps for FaultOps {
    /// Fails the listed rename, or forwards it to `std::fs::rename`.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        match self.renames.iter().find(|(f, t, _)| f == from && t == to) {
            Some((_, _, message)) => Err(std::io::Error::other(*message)),
            None => std::fs::rename(from, to),
        }
    }

    /// Forwards to `std::fs::hard_link`.
    fn hard_link(&self, original: &Path, link: &Path) -> std::io::Result<()> {
        std::fs::hard_link(original, link)
    }

    /// Fails the listed removal, or forwards it to `std::fs::remove_file`.
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        match &self.remove {
            Some((target, message)) if target == path => Err(std::io::Error::other(*message)),
            _ => std::fs::remove_file(path),
        }
    }
}

/// Delegates to `std::fs`. Before any rename onto `canonical` it records whether
/// `canonical` holds `original_bytes` at that moment. The swap makes one such
/// rename, the step-3 rename of the encrypted copy.
struct CanonicalWatch {
    canonical: PathBuf,
    original_bytes: Vec<u8>,
    held_original: RefCell<Option<bool>>,
}

impl SwapOps for CanonicalWatch {
    /// Records the canonical path's bytes when the rename targets it, then renames.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        if to == self.canonical.as_path() {
            let held = bytes_at(&self.canonical).as_deref() == Some(self.original_bytes.as_slice());
            *self.held_original.borrow_mut() = Some(held);
        }
        std::fs::rename(from, to)
    }

    /// Forwards to `std::fs::hard_link`.
    fn hard_link(&self, original: &Path, link: &Path) -> std::io::Result<()> {
        std::fs::hard_link(original, link)
    }

    /// Forwards to `std::fs::remove_file`.
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        std::fs::remove_file(path)
    }
}

/// An injected step-3 failure with a complete unwind leaves the original at the
/// canonical path, byte-identical, with both siblings at their names. The aside
/// link and the encrypted copy are gone, and the detail is the cause alone.
#[test]
fn step3_rename_failure_leaves_the_original_byte_identical_at_the_canonical_path() {
    let dir = seam_dir("step3-failure");
    let e = Estate::plant(&dir);
    let ops = FaultOps {
        renames: vec![(e.copy.clone(), e.original.clone(), "injected step-3 failure")],
        remove: None,
    };

    let detail = swap_failed_detail(swap_files_in_place_with(&e.original, &e.copy, &ops));

    assert_eq!(
        detail,
        format!(
            "rename onto {} failed: injected step-3 failure",
            e.original.display()
        )
    );
    assert_eq!(bytes_at(&e.original), Some(ORIGINAL.to_vec()), "the original at the canonical path");
    assert_eq!(bytes_at(&e.wal), Some(WAL.to_vec()), "the -wal back at its name");
    assert_eq!(bytes_at(&e.shm), Some(SHM.to_vec()), "the -shm back at its name");
    assert!(!present(&e.aside), "the aside link is removed once the unwind completes");
    assert!(!present(&e.copy), "the encrypted copy is removed");
    let _ = std::fs::remove_dir_all(&dir);
}

/// At the moment the encrypted copy is renamed onto the canonical path, that path
/// still holds the original's bytes. The swap then lands, and the aside link keeps
/// the original.
#[test]
fn canonical_path_holds_the_original_when_the_step3_rename_runs() {
    let dir = seam_dir("canonical-holds");
    let e = Estate::plant(&dir);
    let ops = CanonicalWatch {
        canonical: e.original.clone(),
        original_bytes: ORIGINAL.to_vec(),
        held_original: RefCell::new(None),
    };

    let result = swap_files_in_place_with(&e.original, &e.copy, &ops);

    assert_eq!(
        *ops.held_original.borrow(),
        Some(true),
        "the canonical path held the original's bytes when the step-3 rename ran"
    );
    let (aside, moved) = result.expect("the swap succeeds with no injected fault");
    assert_eq!(aside, e.aside);
    assert_eq!(moved.len(), 2, "both siblings were set aside");
    assert_eq!(bytes_at(&e.original), Some(COPY.to_vec()), "the canonical path holds the copy");
    assert_eq!(bytes_at(&e.aside), Some(ORIGINAL.to_vec()), "the aside link holds the original");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed move-back of a sidelined sibling keeps the aside link and that
/// sibling where they are. The detail names both paths and the error. The sibling
/// that did move back is at its canonical name, and the original is intact.
#[test]
fn failed_sibling_move_back_keeps_the_aside_and_the_sidelined_sibling_and_names_them() {
    let dir = seam_dir("move-back-fails");
    let e = Estate::plant(&dir);
    let sidelined_wal = sibling(&e.aside, "-wal");
    let ops = FaultOps {
        renames: vec![
            (e.copy.clone(), e.original.clone(), "injected step-3 failure"),
            (sidelined_wal.clone(), e.wal.clone(), "injected move-back failure"),
        ],
        remove: None,
    };

    let detail = swap_failed_detail(swap_files_in_place_with(&e.original, &e.copy, &ops));

    assert_eq!(
        detail,
        format!(
            "rename onto {} failed: injected step-3 failure; the unwind did not complete: \
             could not move {} back to {}: injected move-back failure; kept on disk: {}, {}",
            e.original.display(),
            sidelined_wal.display(),
            e.wal.display(),
            e.aside.display(),
            sidelined_wal.display(),
        )
    );
    assert_eq!(bytes_at(&e.aside), Some(ORIGINAL.to_vec()), "the aside holds the original");
    assert_eq!(bytes_at(&sidelined_wal), Some(WAL.to_vec()), "the sidelined -wal holds its bytes");
    assert_eq!(bytes_at(&e.original), Some(ORIGINAL.to_vec()), "the canonical original is intact");
    assert_eq!(bytes_at(&e.shm), Some(SHM.to_vec()), "the -shm, which did move back, is at its name");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed removal of the encrypted copy is reported by its path, and the aside
/// link stays on disk because the unwind did not complete. The canonical original
/// is intact.
#[test]
fn failed_copy_removal_is_reported_and_keeps_the_aside() {
    let dir = seam_dir("copy-removal-fails");
    let e = Estate::plant(&dir);
    let ops = FaultOps {
        renames: vec![(e.copy.clone(), e.original.clone(), "injected step-3 failure")],
        remove: Some((e.copy.clone(), "injected copy-removal failure")),
    };

    let detail = swap_failed_detail(swap_files_in_place_with(&e.original, &e.copy, &ops));

    assert_eq!(
        detail,
        format!(
            "rename onto {} failed: injected step-3 failure; the unwind did not complete: \
             could not remove the encrypted copy {}: injected copy-removal failure; \
             kept on disk: {}",
            e.original.display(),
            e.copy.display(),
            e.aside.display(),
        )
    );
    assert_eq!(bytes_at(&e.aside), Some(ORIGINAL.to_vec()), "the aside holds the original");
    assert_eq!(bytes_at(&e.original), Some(ORIGINAL.to_vec()), "the canonical original is intact");
    assert_eq!(bytes_at(&e.wal), Some(WAL.to_vec()), "the -wal moved back");
    assert_eq!(bytes_at(&e.shm), Some(SHM.to_vec()), "the -shm moved back");
    assert_eq!(bytes_at(&e.copy), Some(COPY.to_vec()), "the copy the failed removal left in place");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed removal of the aside link, after the step-3 rename has failed, leaves
/// the unwind incomplete. The detail names the aside as kept, and the aside still
/// holds the original. The canonical path holds the original, the siblings are
/// back at their names, and the encrypted copy is gone. The fault also fails the
/// step-2 pre-clean removal of the aside, whose error the swap discards. No aside
/// exists at that point, so that failure changes nothing on disk.
#[test]
fn failed_aside_removal_is_reported_and_keeps_the_aside() {
    let dir = seam_dir("aside-removal-fails");
    let e = Estate::plant(&dir);
    let ops = FaultOps {
        renames: vec![(e.copy.clone(), e.original.clone(), "injected step-3 failure")],
        remove: Some((e.aside.clone(), "injected aside-removal failure")),
    };

    let detail = swap_failed_detail(swap_files_in_place_with(&e.original, &e.copy, &ops));

    assert_eq!(
        detail,
        format!(
            "rename onto {} failed: injected step-3 failure; the unwind did not complete: \
             could not remove the aside link {}: injected aside-removal failure; \
             kept on disk: {}",
            e.original.display(),
            e.aside.display(),
            e.aside.display(),
        )
    );
    assert_eq!(bytes_at(&e.aside), Some(ORIGINAL.to_vec()), "the aside holds the original");
    assert_eq!(bytes_at(&e.original), Some(ORIGINAL.to_vec()), "the canonical original is intact");
    assert_eq!(bytes_at(&e.wal), Some(WAL.to_vec()), "the -wal moved back");
    assert_eq!(bytes_at(&e.shm), Some(SHM.to_vec()), "the -shm moved back");
    assert!(!present(&e.copy), "the encrypted copy is removed");
    let _ = std::fs::remove_dir_all(&dir);
}
