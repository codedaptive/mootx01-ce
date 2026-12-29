// codechi:test zut
//! `detect_estate_file_state`: plaintext, ciphertext, empty and absent, links, FIFOs,
//! live siblings and hard links.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

#[test]
fn detection_classifies_all_three_states() {
    let dir = tmp_dir("detect");
    let estate = make_plaintext_estate(&dir, 20);
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    assert_eq!(
        detect_estate_file_state(&dir.join("nope.sqlite")),
        EstateFileState::Absent
    );
    // A directory at the estate path is not a plaintext database.
    assert_eq!(detect_estate_file_state(&dir), EstateFileState::Absent);
    // Garbage bytes are ciphertext, never absent.
    let garbage = dir.join("garbage.sqlite");
    std::fs::write(&garbage, [0xAAu8; 64]).unwrap();
    assert_eq!(detect_estate_file_state(&garbage), EstateFileState::Ciphertext);
    // Too short to hold the magic: ciphertext, so nothing overwrites it.
    let short = dir.join("short.sqlite");
    std::fs::write(&short, b"SQL").unwrap();
    assert_eq!(detect_estate_file_state(&short), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// R-38: a zero-length regular file is `Empty`; 1 to 15 bytes stay
/// `Ciphertext` (C-2). R-46: `Empty` is decided on the path itself, so a link
/// to an empty file is `Ciphertext`.
#[test]
fn detection_names_a_zero_length_file_empty() {
    let dir = tmp_dir("detect-empty");
    let empty = dir.join("empty.sqlite");
    std::fs::write(&empty, b"").unwrap();
    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Empty);
    for len in [1usize, 15] {
        let short = dir.join(format!("short-{len}.sqlite"));
        std::fs::write(&short, vec![0u8; len]).unwrap();
        assert_eq!(detect_estate_file_state(&short), EstateFileState::Ciphertext, "{len} bytes");
    }
    #[cfg(unix)]
    {
        let link = dir.join("link-to-empty.sqlite");
        std::os::unix::fs::symlink(&empty, &link).unwrap();
        assert_eq!(detect_estate_file_state(&link), EstateFileState::Ciphertext);
    }
    // An empty file is not a conversion source.
    match export_encrypted_copy(&empty, &dir.join("copy.sqlite"), &KEY) {
        Err(MigrationError::SourceNotPlaintext { .. }) => {}
        other => panic!("an empty file is not plaintext: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Regression scenario (R-46): a link to `/dev/null` reads zero bytes and is
/// still `Ciphertext`. More than one check guards it: `lstat` says the path is
/// a link, not a regular file; `fstat` says the opened file is a device; and on
/// unix the two name different files. The link-to-FIFO test below gates the
/// `O_NONBLOCK` open.
#[cfg(unix)]
#[test]
fn detection_names_a_link_to_dev_null_ciphertext() {
    let dir = tmp_dir("detect-devnull");
    let link = dir.join("link-to-null.sqlite");
    std::os::unix::fs::symlink("/dev/null", &link).unwrap();
    assert_eq!(detect_estate_file_state(&link), EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// C-4 / I-3: an entry that is neither a regular file nor a link (here a FIFO)
/// is `Ciphertext`, and the call returns. The test checks that outcome and that
/// the call does not block; it does not check whether the entry was opened. An
/// `O_NONBLOCK` open that is closed again leaves nothing to observe afterwards: a
/// writer-side `O_WRONLY | O_NONBLOCK` open failing with ENXIO shows only that no
/// reader remains, so the name claims the outcome and the return, nothing more.
/// Opening a FIFO for reading blocks until a writer appears, so the call runs on
/// a thread: if it has not returned in 5 s the test opens the write end to
/// release it, then fails, rather than hanging the suite.
#[cfg(unix)]
#[test]
fn detection_names_a_fifo_ciphertext_and_returns() {
    let dir = tmp_dir("detect-fifo");
    let fifo = dir.join("fifo.sqlite");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success(), "mkfifo failed");
    let (tx, rx) = std::sync::mpsc::channel();
    let probe = fifo.clone();
    let worker = std::thread::spawn(move || {
        let _ = tx.send(detect_estate_file_state(&probe));
    });
    let state = match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(state) => state,
        Err(_) => {
            // Release the blocked open, then fail.
            let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
            let _ = worker.join();
            let _ = std::fs::remove_dir_all(&dir);
            panic!("detection blocked opening a FIFO");
        }
    };
    let _ = worker.join();
    assert_eq!(state, EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The header read follows links and opens with `O_NONBLOCK`, so the open of a
/// link to a FIFO with no writer returns instead of blocking, and the `fstat`
/// check then refuses the FIFO, so nothing is read. This test is the gate for
/// that flag: dropping `O_NONBLOCK` makes the open block. It has the same 5 s
/// watchdog as the FIFO test: if the call has not returned in 5 s, the test
/// opens the FIFO's write end to release it, then fails.
#[cfg(unix)]
#[test]
fn detection_classifies_a_link_to_a_fifo_without_blocking() {
    let dir = tmp_dir("detect-link-fifo");
    let fifo = dir.join("fifo.sqlite");
    let link = dir.join("link-to-fifo.sqlite");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success(), "mkfifo failed");
    std::os::unix::fs::symlink(&fifo, &link).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let probe = link.clone();
    let worker = std::thread::spawn(move || {
        let _ = tx.send(detect_estate_file_state(&probe));
    });
    let state = match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(state) => state,
        Err(_) => {
            // Release the blocked open, then fail.
            let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
            let _ = worker.join();
            let _ = std::fs::remove_dir_all(&dir);
            panic!("detection blocked opening a link to a FIFO");
        }
    };
    let _ = worker.join();
    assert_eq!(state, EstateFileState::Ciphertext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// C-3 / R-55: a zero-length file whose `-wal` or `-journal` holds bytes is not
/// a new database: SQLite would read (and may discard) that sibling on open.
/// Only absent or zero-length regular siblings leave it `Empty`; a sibling that
/// is a link is `Ciphertext` even when it points at an empty file, because the
/// sibling is classified with `lstat`, never followed.
#[test]
fn detection_names_an_empty_file_with_a_live_sibling_ciphertext() {
    let dir = tmp_dir("detect-sibling");
    let empty = dir.join("estate.sqlite");
    std::fs::write(&empty, b"").unwrap();
    let wal = dir.join("estate.sqlite-wal");
    let journal = dir.join("estate.sqlite-journal");

    std::fs::write(&wal, b"").unwrap();
    std::fs::write(&journal, b"").unwrap();
    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Empty, "zero-length siblings");

    std::fs::write(&wal, [1u8]).unwrap();
    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Ciphertext, "-wal with bytes");
    std::fs::remove_file(&wal).unwrap();

    std::fs::write(&journal, [1u8]).unwrap();
    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Ciphertext, "-journal with bytes");
    std::fs::remove_file(&journal).unwrap();

    std::fs::create_dir(&wal).unwrap();
    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Ciphertext, "-wal directory");
    std::fs::remove_dir(&wal).unwrap();

    #[cfg(unix)]
    {
        let target = dir.join("elsewhere-empty");
        std::fs::write(&target, b"").unwrap();
        std::os::unix::fs::symlink(&target, &wal).unwrap();
        assert_eq!(
            detect_estate_file_state(&empty),
            EstateFileState::Ciphertext,
            "-wal link to an empty file"
        );
        std::fs::remove_file(&wal).unwrap();
    }

    assert_eq!(detect_estate_file_state(&empty), EstateFileState::Empty, "no siblings");
    let _ = std::fs::remove_dir_all(&dir);
}

/// R-55: `Empty` needs `nlink == 1` on both the `lstat` and `fstat` records, so
/// no key is written into an inode another path reaches. With a second hard
/// link both names are `Ciphertext`; once the second name is gone the same
/// inode is `Empty` again, so the link count, not the name, decides. Unix only:
/// Windows Rust has no stable link count, so the check is not made there.
#[cfg(unix)]
#[test]
fn detection_names_an_empty_file_with_a_second_hard_link_ciphertext() {
    let dir = tmp_dir("detect-hardlink");
    let estate = dir.join("estate.sqlite");
    let alias = dir.join("alias.sqlite");
    std::fs::write(&estate, b"").unwrap();
    std::fs::hard_link(&estate, &alias).unwrap();
    assert_eq!(
        detect_estate_file_state(&estate),
        EstateFileState::Ciphertext,
        "zero-length file with a second hard link, at the estate name"
    );
    assert_eq!(
        detect_estate_file_state(&alias),
        EstateFileState::Ciphertext,
        "the same inode at the second name"
    );
    std::fs::remove_file(&alias).unwrap();
    assert_eq!(
        detect_estate_file_state(&estate),
        EstateFileState::Empty,
        "one link left: the link count, not the name, decides"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// R-55, the `opened` record: `is_empty_regular_file` must refuse a link added
/// after the `lstat`. The `lstat` record is taken before `hard_link` and shows
/// one link; the `fstat` record is taken after it and shows two on the same
/// inode, so only the `opened` link-count condition can refuse that pair. The
/// pre-link pair is the positive control, so the test cannot pass by always
/// returning false.
#[cfg(unix)]
#[test]
fn empty_file_test_refuses_a_link_added_after_lstat() {
    let dir = tmp_dir("empty-test-late-link");
    let estate = dir.join("estate.sqlite");
    let alias = dir.join("alias.sqlite");
    std::fs::write(&estate, b"").unwrap();

    let lstat_meta = std::fs::symlink_metadata(&estate).unwrap();
    let pre_link_file = std::fs::File::open(&estate).unwrap();
    let pre_link_fstat = pre_link_file.metadata().unwrap();
    assert!(
        is_empty_regular_file(&lstat_meta, &pre_link_fstat),
        "positive control: one link at lstat and at fstat"
    );

    std::fs::hard_link(&estate, &alias).unwrap();
    let post_link_file = std::fs::File::open(&estate).unwrap();
    let post_link_fstat = post_link_file.metadata().unwrap();
    assert!(
        !is_empty_regular_file(&lstat_meta, &post_link_fstat),
        "a link added after lstat: the fstat record shows two links on the same inode"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
