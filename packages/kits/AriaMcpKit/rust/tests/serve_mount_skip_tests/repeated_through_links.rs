//! G5 and G6 (unix): a mount whose directory is a symlink onto a served
//! directory, or whose `estate.sqlite` is a hard link or symlink onto a served
//! estate's file, is skipped before any open and the rest is served.

use genius_locus_kit::EstateRecord;

use crate::scratch;
use scratch::ScratchDir;

use super::serve_child::{Outcome, ServeChild};
use super::served_listing::{admin_listing, assert_served};
use super::support::{directory_listing, directory_repeated, record_in, recorded_skip, REPORTED_PREFIX};

/// The files an estate open creates beside `estate.sqlite` in the estate's own
/// directory: SQLite's write-ahead log and shared-memory index, the manifest the
/// open refreshes, and the queue database.
#[cfg(unix)]
const OPEN_SIDECARS: [&str; 4] = ["estate.sqlite-wal", "estate.sqlite-shm", "estate.json", "estate.queue.sqlite"];

/// The message for a mount whose estate file is already served, naming the mount's
/// own `estate.sqlite` path.
#[cfg(unix)]
fn estate_file_repeated(record: &EstateRecord) -> String {
    format!("the estate file {} is already served; an estate is served once", record.database_path().display())
}

#[cfg(unix)]
// slow: end-to-end product validation (live estate) (7.769 s solo).
#[test]
fn a_mount_through_a_symlink_onto_a_served_directory_is_skipped_and_the_rest_is_served() {
    let home = ScratchDir::new("serve-mount-skip-g5");
    let root = home.path().to_path_buf();
    let mut child = ServeChild::spawn("skip-symlinked-directories", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    let port = match outcome {
        Outcome::Listening(port) => port,
        Outcome::Exited => panic!(
            "the serve must skip mounts D and E and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        ),
    };

    // Each line names the alias's own directory, as its record names it, not the
    // directory the symlink resolves to.
    let expected: Vec<String> = ["delta", "epsilon"]
        .iter()
        .map(|name| recorded_skip(name, &directory_repeated(&record_in(&root, name).directory)))
        .collect();
    assert_eq!(child.skip_lines(), expected, "stderr:\n{}", child.stderr_text());
    child.assert_reported_equals_skip_lines();

    // The aliased estates, the default and mount A, are still open and hosted.
    assert_served(
        &admin_listing(port),
        &[child.fixture("default"), child.fixture("alpha")],
        &child.stderr_text(),
    );
}

#[cfg(unix)]
// slow: end-to-end product validation (live estate) (6.978 s solo).
#[test]
fn a_mount_whose_estate_file_is_a_served_estates_file_is_skipped_and_the_rest_is_served() {
    let home = ScratchDir::new("serve-mount-skip-g6");
    let root = home.path().to_path_buf();
    let mut child = ServeChild::spawn("skip-repeated-estate-files", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    let port = match outcome {
        Outcome::Listening(port) => port,
        Outcome::Exited => panic!(
            "the serve must skip mounts F and H and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        ),
    };

    // The refusal comes BEFORE any open. Every open runs before the transport binds,
    // so once the child listens, an open of F or H would already have left its
    // mark: a write-ahead log, shared-memory index, manifest or queue database in
    // the mount's own directory, and the open's `opening mounted SQLite estate at
    // "…"` line (or its `cannot open` refusal) naming the mount's own path. Neither
    // directory gains or loses an entry, and the only stderr lines naming the
    // mount's path are its skip line and the reporter's copy of it.
    for name in ["zeta", "eta"] {
        let record = record_in(&root, name);
        assert_eq!(
            directory_listing(&record.directory),
            child.digest(&format!("{name}-listing")),
            "mount {name}'s directory must be unchanged: the mount is skipped before any open; stderr:\n{}",
            child.stderr_text()
        );
        for sidecar in OPEN_SIDECARS {
            assert!(
                !record.directory.join(sidecar).exists(),
                "mount {name}'s directory must not hold {sidecar}: the mount is skipped before any open; stderr:\n{}",
                child.stderr_text()
            );
        }
        let skip = recorded_skip(name, &estate_file_repeated(&record));
        let reported = format!("{REPORTED_PREFIX}{skip}");
        let path = record.database_path().display().to_string();
        let open_lines: Vec<&String> =
            child.stderr.iter().filter(|line| line.contains(&path) && **line != skip && **line != reported).collect();
        assert!(
            open_lines.is_empty(),
            "no open may name mount {name}'s estate file; got {open_lines:?}; stderr:\n{}",
            child.stderr_text()
        );
    }

    // Each line names the mount's own `estate.sqlite` path (the link), not the file
    // it resolves to.
    let expected: Vec<String> = ["zeta", "eta"]
        .iter()
        .map(|name| recorded_skip(name, &estate_file_repeated(&record_in(&root, name))))
        .collect();
    assert_eq!(child.skip_lines(), expected, "stderr:\n{}", child.stderr_text());
    child.assert_reported_equals_skip_lines();

    // The linked estates, the default and mount A, are still open and hosted.
    assert_served(
        &admin_listing(port),
        &[child.fixture("default"), child.fixture("alpha")],
        &child.stderr_text(),
    );
}
