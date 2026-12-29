//! Real-binary integration tests for SQLite mounts whose estate file or estate is already served.
//! Integration group: a real `mootx01 serve` child process on real estates and real SQLite files.
//! Nothing here probes a SQLite lock. The runtime skips a repeat by estate directory or file identity;
//! a repeated estate UUID is refused inside the open and skipped as an open failure.
//!
//! The file-symlink twin expects the CLI's posture refusal, not the runtime's "the estate file ... is
//! already served" text that Swift's openAll test expects. `runtime_estate_for_record` (serve.rs) resolves
//! each mount's posture before the runtime sees it, and that resolve reads the manifest through
//! `EstateCatalog::verify_files_stay_inside`, which refuses a symlinked estate file. A hard link passes
//! that check, so the runtime's file check skips it.
//! The open-failed alias is a hard link because the CLI refuses a symlinked estate file (estate.sqlite)
//! before the runtime. The copy's open fails on the served estate's UUID, so the copy is not held and
//! the alias, the same file, reaches its own open and fails the same way.
use super::support::{filenames, open_line, skip_line, Repetition, Scratch};

#[test]
fn a_prepared_mount_whose_file_symlinks_to_an_earlier_opened_mount_is_skipped_before_its_open() {
    check(Repetition::FileSymlink);
}

#[test]
fn a_prepared_mount_whose_file_hard_links_to_an_earlier_opened_mount_is_skipped_before_its_open() {
    check(Repetition::FileHardLink);
}

#[test]
fn a_mount_whose_open_failed_is_not_held_so_its_alias_reaches_its_own_open() {
    let scratch = Scratch::new();
    scratch.create("served");
    let (copy, alias, uuid) = scratch.failed_open_aliases();
    let mut child = scratch.serve(&["copy", "alias"]);
    let stderr = child.wait_for_skip(None);
    for (position, name, directory) in [(1, "copy", &copy), (2, "alias", &alias)] {
        let database = directory.join("estate.sqlite").to_string_lossy().into_owned();
        let expected = format!("mootx01 serve: mount '#{position} {name}' skipped: aria-mcp: cannot open SQLite estate at {database:?}: estate {uuid} is already served; an estate is served once; remove `--mount #{position} {name}` from the command.");
        assert_eq!(stderr.lines().filter(|line| *line == open_line(directory)).count(), 1, "stderr:\n{stderr}");
        assert_eq!(stderr.lines().filter(|line| *line == expected).count(), 1, "stderr:\n{stderr}");
    }
    assert!(!stderr.contains("mootx01 serve fatal"), "stderr:\n{stderr}");
    assert!(scratch.estate("served").join("estate.pid").exists());
}

/// Serves `first` and a `dup` that repeats its estate file; `dup` is skipped and `first` opens.
fn check(repetition: Repetition) {
    let scratch = Scratch::new();
    scratch.create("served");
    scratch.create("first");
    let first = scratch.estate("first");
    let duplicate = scratch.duplicate(&first, repetition);
    let before = filenames(&duplicate);
    scratch.register("dup", &duplicate);
    let mut child = scratch.serve(&["first", "dup"]);
    let stderr = child.wait_for_skip(Some(&first.join("estate.pid")));
    assert_eq!(stderr.lines().filter(|line| *line == skip_line(&duplicate, repetition, 2)).count(), 1,
        "expected duplicate skip; stderr:\n{stderr}");
    assert_eq!(stderr.lines().filter(|line| *line == open_line(&first)).count(), 1, "stderr:\n{stderr}");
    assert!(!stderr.lines().any(|line| line == open_line(&duplicate)), "stderr:\n{stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "stderr:\n{stderr}");
    assert!(!duplicate.join("estate.pid").exists());
    assert_eq!(filenames(&duplicate), before);
}
