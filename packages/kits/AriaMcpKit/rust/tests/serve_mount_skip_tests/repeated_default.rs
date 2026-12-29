//! G2: a mount that is a byte copy of the default estate is skipped and the
//! rest is served; the refused duplicate's files stay unchanged (ignored until
//! GeniusLocusKit reads the estate id before the open).

use crate::scratch;
use scratch::ScratchDir;

use super::serve_child::{Outcome, ServeChild};
use super::served_listing::{admin_listing, assert_served};
use super::support::{directory_digest, path_text, record_in, recorded_skip};

// slow: end-to-end product validation (live estate) (6.985 s solo).
#[test]
fn a_mount_repeating_the_default_estate_is_skipped_and_the_rest_is_served() {
    let home = ScratchDir::new("serve-mount-skip-g2");
    let mut child = ServeChild::spawn("skip-copied-default", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    let port = match outcome {
        Outcome::Listening(port) => port,
        Outcome::Exited => panic!(
            "the serve must skip the copied default and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        ),
    };

    let default_id = child.fixture("default");
    let skips = child.skip_lines();
    assert_eq!(skips.len(), 1, "exactly one mount is skipped; stderr:\n{}", child.stderr_text());
    // The coordinator refuses the repeated UUID inside the open (`DuplicateEstate`),
    // and the open error names it in lowercase hyphenated form.
    let copy = record_in(home.path(), "copy");
    assert_eq!(
        skips[0],
        recorded_skip(
            "copy",
            &format!(
                "aria-mcp: cannot open SQLite estate at {}: estate {} is already served; an estate is served once",
                path_text(&copy),
                default_id.hyphenated()
            )
        ),
        "stderr:\n{}",
        child.stderr_text()
    );
    child.assert_reported_equals_skip_lines();

    // The default and the good mount only, both still open and hosted: the copy's
    // refused open, which named the default's UUID, closed nothing.
    assert_served(&admin_listing(port), &[default_id, child.fixture("alpha")], &child.stderr_text());
}

// slow: the copied-default child opens three SQLite estates; not measured, because the test is ignored.
#[test]
#[ignore = "waits for GLK glk-duplicate-id-before-open: the refused duplicate's estate.sqlite changes inside open_mount before the refusal"]
fn a_refused_duplicate_mount_leaves_its_files_unchanged() {
    let home = ScratchDir::new("serve-mount-skip-r1");
    let mut child = ServeChild::spawn("skip-copied-default", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    if let Outcome::Exited = outcome {
        panic!(
            "the serve must skip the copied default and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        );
    }

    // A refused duplicate writes nothing. The copy's own directory (every
    // file's bytes, and the listing) is the same after the serve ends as it was
    // before the serve started: no file rewritten, no `db.key`, `estate.json`
    // refresh or leftover `-wal` / `-shm`. The default's files are not compared:
    // its host's duty workers write them legitimately.
    let copy = record_in(home.path(), "copy");
    let before = child.digest("copy");
    child.stop();
    let after = directory_digest(&copy.directory);
    assert_eq!(after, before, "the refused copy's directory must be unchanged; stderr:\n{}", child.stderr_text());
}
