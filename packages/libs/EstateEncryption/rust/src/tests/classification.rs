// codechi:test zut
//! Classification of the estate path: directories, unreadable paths, links, FIFOs,
//! hard-linked siblings, and the header open flags.

use crate::*;
use super::support::*;
#[cfg(unix)]
use crate::test_support::make_plaintext_estate;

// ─── Classification of the estate path ──────────────────────────────────

/// Guards: a real directory and a missing path are `Absent`. Both sit beside the
/// link rules, so a change to those rules must not turn either into a
/// ciphertext or plaintext verdict.
#[test]
fn classify_a_real_directory_and_a_missing_path_as_absent() {
    let dir = tmp_dir("classify-absent");
    assert_eq!(detect_estate_file_state(&dir), EstateFileState::Absent);
    assert_eq!(
        detect_estate_file_state(&dir.join("missing.sqlite")),
        EstateFileState::Absent
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// C-2 / I-3: when `lstat` fails for a reason other than not-found, the path is
/// `Ciphertext`, never `Absent`. A directory with mode 0o000 denies search to
/// the owner, so `lstat` of a file inside it fails with EACCES, and an estate
/// there must not be taken for a missing one. A root process passes the search
/// check, so the failure cannot be produced there: the test then returns
/// without asserting.
#[cfg(unix)]
#[test]
fn classify_a_path_behind_an_unsearchable_directory_as_ciphertext() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tmp_dir("classify-eacces");
    let locked = root.join("locked");
    std::fs::create_dir(&locked).unwrap();
    let estate = locked.join("estate.sqlite");
    std::fs::write(&estate, [0xAAu8; 64]).unwrap();
    let _scratch = ScratchTree {
        root: root.clone(),
        locked: Some(locked.clone()),
    };
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    match std::fs::symlink_metadata(&estate) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {}
        _ => {
            announce_skip(
                "classify_a_path_behind_an_unsearchable_directory_as_ciphertext",
                "lstat through a 0o000 directory did not fail with PermissionDenied (running as root?)",
            );
            return;
        }
    }
    assert_eq!(
        detect_estate_file_state(&estate),
        EstateFileState::Ciphertext
    );
}

/// C-2 / I-3: a path whose parent is a regular file fails `lstat` with ENOTDIR,
/// which is not not-found, so the path is `Ciphertext`, never `Absent`. The test
/// is unix only: on Windows the same layout is a not-found error, and the path
/// is `Absent` there.
#[cfg(unix)]
#[test]
fn classify_a_path_under_a_regular_file_as_ciphertext() {
    let dir = tmp_dir("classify-enotdir");
    let _scratch = ScratchTree {
        root: dir.clone(),
        locked: None,
    };
    let afile = dir.join("afile");
    std::fs::write(&afile, b"a regular file, not a directory").unwrap();
    let estate = afile.join("estate.db");
    assert_eq!(
        detect_estate_file_state(&estate),
        EstateFileState::Ciphertext
    );
}

/// A link whose target does not exist is `Ciphertext`: the entry is there, and
/// the open that follows the link fails. It is not `Absent`.
#[cfg(unix)]
#[test]
fn classify_a_dangling_link_as_ciphertext() {
    let dir = tmp_dir("classify-dangling");
    let link = dir.join("estate.sqlite");
    std::os::unix::fs::symlink(dir.join("nowhere.sqlite"), &link).unwrap();
    assert_eq!(detect_estate_file_state(&link), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A link to a directory is `Ciphertext`. The entry at the path is a link, not
/// a directory, so the `Absent` rule for directories does not apply. Once
/// followed, the target is not a regular file, so it is never read.
#[cfg(unix)]
#[test]
fn classify_a_link_to_a_directory_as_ciphertext() {
    let dir = tmp_dir("classify-link-dir");
    let target = dir.join("a-directory");
    std::fs::create_dir(&target).unwrap();
    let link = dir.join("estate.sqlite");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(detect_estate_file_state(&link), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A link to a FIFO whose buffer holds the 16-byte plaintext magic is
/// `Ciphertext`. The rule is decided on the opened file's type: a FIFO is not a
/// regular file, so its bytes are never read as a header, whatever they say.
/// The test keeps a read-write descriptor open on the FIFO, so the link's open
/// cannot block and the magic really is there to be read. The watchdog is the
/// one the other FIFO tests use: if classification has not returned in 5 s, the
/// test closes its writer so a blocked read sees end of file, then fails.
#[cfg(unix)]
#[test]
fn classify_a_link_to_a_fifo_holding_the_magic_as_ciphertext() {
    use std::io::{Read, Write};
    let dir = tmp_dir("classify-link-fifo-magic");
    let fifo = dir.join("fifo.sqlite");
    let link = dir.join("link-to-fifo.sqlite");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success(), "mkfifo failed");
    std::os::unix::fs::symlink(&fifo, &link).unwrap();
    let mut writer = std::fs::OpenOptions::new().read(true).write(true).open(&fifo).unwrap();
    writer.write_all(&PLAINTEXT_SQLITE_MAGIC).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let probe = link.clone();
    let worker = std::thread::spawn(move || {
        let _ = tx.send(detect_estate_file_state(&probe));
    });
    let state = match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(state) => state,
        Err(_) => {
            drop(writer);
            let _ = worker.join();
            let _ = std::fs::remove_dir_all(&dir);
            panic!("classification blocked on a link to a FIFO");
        }
    };
    let _ = worker.join();
    assert_eq!(
        state,
        EstateFileState::Ciphertext,
        "a link to a FIFO is never read as a header"
    );
    // The magic must still be in the pipe: detection took the state without
    // reading it. The writer is O_RDWR, so a read that finds the pipe empty
    // blocks instead of seeing end of file. The read therefore runs on a
    // thread the test bounds with recv_timeout; a regression leaves that
    // thread blocked until the test process exits.
    let (bytes_tx, bytes_rx) = std::sync::mpsc::channel();
    let _reader = std::thread::spawn(move || {
        let mut back = [0u8; 16];
        let read = writer.read_exact(&mut back).map(|()| back);
        drop(writer);
        let _ = bytes_tx.send(read);
    });
    match bytes_rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(Ok(bytes)) => assert_eq!(
            bytes, PLAINTEXT_SQLITE_MAGIC,
            "detection must leave the magic in the FIFO"
        ),
        Ok(Err(error)) => panic!("reading the magic back from the FIFO failed: {error}"),
        Err(_) => panic!("the FIFO was empty: detection read the magic"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Guard: a link to a regular plaintext database is `Plaintext`. Links are
/// still followed for the header read; only the `Empty` decision refuses them.
#[cfg(unix)]
#[test]
fn classify_a_link_to_a_plaintext_database_as_plaintext() {
    let dir = tmp_dir("classify-link-plaintext");
    let estate = make_plaintext_estate(&dir, 4);
    let link = dir.join("linked.sqlite");
    std::os::unix::fs::symlink(&estate, &link).unwrap();
    assert_eq!(detect_estate_file_state(&link), EstateFileState::Plaintext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A zero-length estate with a zero-length `-wal` that has a second hard link
/// elsewhere is `Ciphertext`. That sibling inode is reachable under another
/// name, so the estate cannot be treated as a new database. Each sibling must
/// hold exactly one link (R-55), as well as being absent or zero-length.
#[cfg(unix)]
#[test]
fn classify_an_empty_estate_with_a_hard_linked_wal_as_ciphertext() {
    let dir = tmp_dir("classify-hardlink-wal");
    let estate = dir.join("estate.sqlite");
    let wal = dir.join("estate.sqlite-wal");
    std::fs::write(&estate, b"").unwrap();
    std::fs::write(&wal, b"").unwrap();
    std::fs::hard_link(&wal, dir.join("elsewhere-wal")).unwrap();
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The `-journal` form of the test above: a zero-length estate with a
/// zero-length `-journal` that has a second hard link is `Ciphertext`.
#[cfg(unix)]
#[test]
fn classify_an_empty_estate_with_a_hard_linked_journal_as_ciphertext() {
    let dir = tmp_dir("classify-hardlink-journal");
    let estate = dir.join("estate.sqlite");
    let journal = dir.join("estate.sqlite-journal");
    std::fs::write(&estate, b"").unwrap();
    std::fs::write(&journal, b"").unwrap();
    std::fs::hard_link(&journal, dir.join("elsewhere-journal")).unwrap();
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Guard: a zero-length `-journal` with exactly one link leaves a zero-length
/// estate `Empty`. The link rule must not refuse an ordinary leftover.
#[test]
fn classify_an_empty_estate_with_a_single_link_journal_as_empty() {
    let dir = tmp_dir("classify-single-journal");
    let estate = dir.join("estate.sqlite");
    std::fs::write(&estate, b"").unwrap();
    std::fs::write(dir.join("estate.sqlite-journal"), b"").unwrap();
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Empty);
    let _ = std::fs::remove_dir_all(&dir);
}

// ─── Classification open flags (R-67) ─────────────────────────────────────────

/// R-67: the classification open adds `O_NOCTTY`, so an estate path that is a
/// terminal cannot become the process's controlling terminal. The values are
/// the platform ABI constants: Darwin and iOS `<sys/fcntl.h>` 0x0002_0000;
/// Linux x86_64 and aarch64 0o400 (`asm-generic/fcntl.h`, which arm64 does not
/// override).
#[cfg(unix)]
#[test]
fn header_open_flags_carry_o_noctty() {
    use crate::open_flags::{ESTATE_HEADER_OPEN_FLAGS, O_NOCTTY, O_NONBLOCK};
    assert!((ESTATE_HEADER_OPEN_FLAGS & O_NOCTTY) != 0, "{ESTATE_HEADER_OPEN_FLAGS:#x}");
    assert!((ESTATE_HEADER_OPEN_FLAGS & O_NONBLOCK) != 0, "{ESTATE_HEADER_OPEN_FLAGS:#x}");
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    assert_eq!(O_NOCTTY, 0x0002_0000);
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    assert_eq!(O_NOCTTY, 0o400);
}
