//! T5 and T6: `remove_database` keeps a directory at the path or a sibling name, and
//! unlinks a link to a directory without following it.

use super::support::{assert_planted_directory_intact, planted_directory};
use crate::test_support::Scratch;
use estate_encryption::*;

/// T5a. `remove_database` leaves a directory at the path and its contents in place.
#[test]
fn t05a_remove_database_keeps_a_directory_at_the_path() {
    let scratch = Scratch::new("t5a-remove-dir");
    let at_path = scratch.path().join("held.sqlite");
    planted_directory(&at_path);

    remove_database(&at_path);

    assert_planted_directory_intact(&at_path);
}

/// T5b. A regular file at the path is removed while a directory at its `-journal`,
/// `-wal` or `-shm` sibling name is left in place with its contents.
#[test]
fn t05b_remove_database_keeps_a_sibling_directory() {
    let scratch = Scratch::new("t5b-remove-sibling-dirs");
    for suffix in ["-journal", "-wal", "-shm"] {
        let work = scratch.path().join(suffix.trim_start_matches('-'));
        std::fs::create_dir(&work).expect("create the work directory");
        let database = work.join("held.sqlite");
        std::fs::write(&database, b"a regular database file").expect("write the database");
        let sibling_dir = work.join(format!("held.sqlite{suffix}"));
        planted_directory(&sibling_dir);

        remove_database(&database);

        assert!(
            std::fs::symlink_metadata(&database).is_err(),
            "the regular file at the database path must be removed beside a directory at {suffix}"
        );
        assert_planted_directory_intact(&sibling_dir);
    }
}

/// T6 (unix). `remove_database` unlinks a link to a directory without following it,
/// both at the database path and at the `-journal` sibling of a regular file. The
/// target and its contents stay intact, and the regular file is removed.
#[cfg(unix)]
#[test]
fn t06_symlink_to_directory_is_unlinked_not_followed() {
    let scratch = Scratch::new("t6-link-to-dir");
    let target = scratch.path().join("target-dir");
    planted_directory(&target);
    let database = scratch.path().join("held.sqlite");
    std::os::unix::fs::symlink(&target, &database).expect("link the database path");

    remove_database(&database);

    assert!(
        std::fs::symlink_metadata(&database).is_err(),
        "the link at the database path must be removed"
    );
    assert_planted_directory_intact(&target);

    let regular = scratch.path().join("other.sqlite");
    std::fs::write(&regular, b"a regular database file").expect("write the database");
    let journal = scratch.path().join("other.sqlite-journal");
    std::os::unix::fs::symlink(&target, &journal).expect("link the journal path");

    remove_database(&regular);

    assert!(
        std::fs::symlink_metadata(&regular).is_err(),
        "the regular file at the database path must be removed"
    );
    assert!(
        std::fs::symlink_metadata(&journal).is_err(),
        "the link at the journal path must be removed"
    );
    assert_planted_directory_intact(&target);
}
