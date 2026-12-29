// codechi:test zut
//! read_no_follow: the open itself refuses a link (K-2)

use crate::*;
use crate::test_support::fresh_dir;

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// ELOOP, the error an `O_NOFOLLOW` open gives for a link at the last path
/// component. Darwin and Linux number it differently.
#[cfg(any(target_os = "macos", target_os = "ios"))]
const ELOOP: i32 = 62;
#[cfg(target_os = "linux")]
const ELOOP: i32 = 40;

/// A link at the key path is refused BY THE OPEN (ELOOP), not read through
/// and caught afterwards. This is the window between the caller's `lstat` and
/// the open: the load's own classification never reaches `read_no_follow`
/// with a link, so the function is driven directly.
#[cfg(unix)]
#[test]
fn read_no_follow_refuses_a_link_at_open() {
    let dir = fresh_dir("nofollow-link");
    let target = dir.join("real-key");
    std::fs::write(&target, [7u8; 32]).unwrap();
    let link = dir.join("install.key");
    symlink(&target, &link).unwrap();

    let err = read_no_follow(&link, u64::MAX).expect_err("a link must not be read through");
    assert_eq!(err.raw_os_error(), Some(ELOOP), "the open must refuse the link: {err}");
    // The link and its target are left exactly as found (K-2).
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&target).unwrap(), vec![7u8; 32]);
}

/// A FIFO swapped in at the key path fails the read at once; the open does not
/// wait for a writer.
#[cfg(unix)]
#[test]
fn read_no_follow_does_not_block_on_a_fifo() {
    let dir = fresh_dir("nofollow-fifo");
    let fifo = dir.join("install.key");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success(), "mkfifo must succeed");

    let (tx, rx) = std::sync::mpsc::channel();
    let path = fifo.clone();
    std::thread::spawn(move || {
        let _ = tx.send(read_no_follow(&path, u64::MAX).map(|b| b.len()));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("read_no_follow blocked on a FIFO");
    let err = result.expect_err("a FIFO is not a key file");
    assert_eq!(
        err.to_string(),
        "the entry changed while it was opened; links are not followed"
    );
}

/// A limit stops the read after that many bytes, so the manifest check never
/// holds more than its cap plus one byte of a file that grew.
#[test]
fn read_no_follow_reads_at_most_the_limit() {
    let dir = fresh_dir("nofollow-limit");
    let path = dir.join("big");
    std::fs::write(&path, [0x41u8; 100]).unwrap();
    assert_eq!(read_no_follow(&path, 11).unwrap().len(), 11);
    assert_eq!(read_no_follow(&path, u64::MAX).unwrap().len(), 100);
}
