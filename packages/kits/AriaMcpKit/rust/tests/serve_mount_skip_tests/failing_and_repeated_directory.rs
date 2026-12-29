//! G1: a failing recorded mount, a command-line mount repeating a served
//! directory, two failing command-line PostgreSQL mounts and a mount both
//! recorded and given by `--mount` are skipped with their passwords masked, and
//! the rest is served.

use genius_locus_kit::EstateRecord;

use crate::scratch;
use scratch::ScratchDir;

use super::serve_child::{Outcome, ServeChild};
use super::served_listing::{admin_listing, assert_served};
use super::support::{directory_repeated, path_text, record_in, recorded_skip, BANNER, REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT};

/// The password inside `POSTGRES_ARGUMENT`.
const POSTGRES_PASSWORD: &str = "s3cret";

/// `gamma` as the skip line names it: its position, then the argument (no marker,
/// so unchanged).
const GAMMA_NAME: &str = "#1 gamma";

/// `POSTGRES_ARGUMENT` as the skip line names it: its position, then the argument
/// kept up to and including its first `=`, and everything after it,
/// `;Host=127.0.0.1` included, masked.
const POSTGRES_NAME: &str = "#2 Password=***";

/// The two words of the quoted password inside `QUOTED_POSTGRES_ARGUMENT`; neither
/// may reach stderr or the reporter.
const QUOTED_POSTGRES_SECRET_WORDS: [&str; 2] = ["qu0t3d", "p4ss"];

/// `QUOTED_POSTGRES_ARGUMENT` as the skip line names it: its position, then the
/// argument kept up to and including its first `=` (the `host` key's), and
/// everything after it masked.
const QUOTED_POSTGRES_NAME: &str = "#3 host=***";

/// The password key-value pair inside `RECORDED_AND_COMMAND_LINE_ARGUMENT`; it may
/// reach neither stderr nor the reporter.
const RECORDED_AND_COMMAND_LINE_SECRET: &str = "password=x";

/// `RECORDED_AND_COMMAND_LINE_ARGUMENT` as the skip line's `--mount` action names it:
/// its position, then the argument kept up to and including its first `=`, and
/// everything after it masked.
const RECORDED_AND_COMMAND_LINE_MASKED: &str = "#4 host=***";

/// The skip line for a mount given on the command line, named `name`
/// (`#{position} {argument, password masked}`).
fn command_line_skip(name: &str, message: &str) -> String {
    format!("{BANNER} serve: mount '{name}' skipped: {message}; remove `--mount {name}` from the command.")
}

/// The skip line for a mount recorded in the catalog as `name` and also named by
/// `--mount {argument}` on the command line (`argument` is
/// `#{position} {argument, password masked}`): both actions, the unmount first.
fn recorded_and_command_line_skip(name: &str, argument: &str, message: &str) -> String {
    format!(
        "{BANNER} serve: mount '{name}' skipped: {message}; run `{BANNER} db unmount {name}` and remove `--mount {argument}` from the command."
    )
}

// slow: end-to-end product validation (live estate) (6.347 s solo).
#[test]
fn a_failing_mount_and_a_repeated_directory_are_skipped_and_the_rest_is_served() {
    let home = ScratchDir::new("serve-mount-skip-g1");
    let root = home.path().to_path_buf();
    let mut child = ServeChild::spawn("skip-failing-and-repeated-directory", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    let port = match outcome {
        Outcome::Listening(port) => port,
        Outcome::Exited => panic!(
            "the serve must skip mounts B, C, D and both PostgreSQL mounts and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        ),
    };

    let failing = record_in(&root, "beta");
    let both = record_in(&root, "delta");
    let repeat = EstateRecord::new("gamma", record_in(&root, "alpha").directory);
    let skips = child.skip_lines();
    assert_eq!(
        skips.len(),
        5,
        "mounts B, C, both PostgreSQL mounts and D are skipped; stderr:\n{}",
        child.stderr_text()
    );
    // A mount both recorded and given by `--mount` is named by its recorded name,
    // unmasked, and carries both actions, the `--mount` argument password masked.
    // Its password reaches neither stderr nor the reporter, and the reporter receives
    // exactly its skip line.
    let reported = child.reported_lines();
    assert!(
        !child.stderr.iter().chain(reported.iter()).any(|line| line.contains(RECORDED_AND_COMMAND_LINE_SECRET)),
        "mount D's {RECORDED_AND_COMMAND_LINE_SECRET:?} must reach neither stderr nor the reporter; stderr:\n{}",
        child.stderr_text()
    );
    assert_eq!(
        skips[4],
        recorded_and_command_line_skip(
            "delta",
            RECORDED_AND_COMMAND_LINE_MASKED,
            &format!(
                "aria-mcp: cannot open SQLite estate at {}: {REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT}",
                path_text(&both)
            )
        ),
        "stderr:\n{}",
        child.stderr_text()
    );
    assert_eq!(
        reported.get(4),
        Some(&skips[4]),
        "the reporter must receive mount D's skip line; stderr:\n{}",
        child.stderr_text()
    );
    // The recorded mount is named by its recorded name and points at `db unmount`;
    // the command-line mount is named by its argument and points at the command.
    assert_eq!(
        skips[..2],
        [
            recorded_skip(
                "beta",
                &format!(
                    "aria-mcp: cannot open SQLite estate at {}: {REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT}",
                    path_text(&failing)
                )
            ),
            command_line_skip(GAMMA_NAME, &directory_repeated(&repeat.directory)),
        ],
        "stderr:\n{}",
        child.stderr_text()
    );
    // The PostgreSQL open error is the driver's text, kept verbatim; the line's
    // name and action show the argument with its password masked, and no form of
    // the password reaches stderr.
    let postgres_line = &skips[2];
    let postgres_head = format!("{BANNER} serve: mount '{POSTGRES_NAME}' skipped: aria-mcp: cannot open PostgreSQL estate at ");
    let postgres_tail = format!("; remove `--mount {POSTGRES_NAME}` from the command.");
    assert!(
        postgres_line.starts_with(&postgres_head) && postgres_line.ends_with(&postgres_tail),
        "the PostgreSQL skip line must read {postgres_head:?}...{postgres_tail:?}, got {postgres_line:?}"
    );
    assert!(
        !child.stderr.iter().any(|line| line.contains(POSTGRES_PASSWORD)),
        "the PostgreSQL password must not reach stderr; stderr:\n{}",
        child.stderr_text()
    );
    // The libpq-form mount: everything after its first `=` is masked, the quoted
    // password with it, in the skip line and in what the reporter received; no word
    // of the password reaches either.
    let quoted_line = &skips[3];
    let quoted_head =
        format!("{BANNER} serve: mount '{QUOTED_POSTGRES_NAME}' skipped: aria-mcp: cannot open PostgreSQL estate at ");
    let quoted_tail = format!("; remove `--mount {QUOTED_POSTGRES_NAME}` from the command.");
    assert!(
        quoted_line.starts_with(&quoted_head) && quoted_line.ends_with(&quoted_tail),
        "the quoted PostgreSQL skip line must read {quoted_head:?}...{quoted_tail:?}, got {quoted_line:?}"
    );
    assert!(
        !skips.iter().chain(reported.iter()).any(|line| line.contains(POSTGRES_PASSWORD)),
        "no skip line and no reported line may carry the PostgreSQL password; stderr:\n{}",
        child.stderr_text()
    );
    for word in QUOTED_POSTGRES_SECRET_WORDS {
        assert!(
            !skips.iter().chain(reported.iter()).any(|line| line.contains(word)),
            "no skip line and no reported line may carry the quoted password's word {word:?}; stderr:\n{}",
            child.stderr_text()
        );
        assert!(
            !child.stderr.iter().any(|line| line.contains(word)),
            "the quoted password's word {word:?} must not reach stderr; stderr:\n{}",
            child.stderr_text()
        );
    }
    child.assert_reported_equals_skip_lines();

    // The default and mount A only, both still open and hosted: skipping B, C, D and
    // the PostgreSQL mounts closed neither (C names A's files).
    assert_served(
        &admin_listing(port),
        &[child.fixture("default"), child.fixture("alpha")],
        &child.stderr_text(),
    );
}
