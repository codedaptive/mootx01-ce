// codechi:test rit
//! An existing default estate whose database path cannot be read is reported as
//! unchecked; one whose first bytes read as ciphertext keeps the ENCRYPTED line.

use std::path::PathBuf;

use super::support::{run_install_with, Scratch, DISABLED_PREFIX, ESTATE_DATABASE, ESTATE_MANIFEST};

/// The posture line for an estate whose bytes were read and are ciphertext.
const ENCRYPTED_LINE: &str =
    "Estate encryption: the existing estate is already ENCRYPTED; --no-encrypt does not decrypt it and was ignored.";

/// The posture line for an estate whose bytes cannot be read, so it cannot be
/// checked. Nothing was written, which is why the line says so.
const UNREADABLE_LINE: &str =
    "Estate encryption: the existing estate cannot be checked; --no-encrypt was ignored and nothing was changed.";

/// The prefix every posture line shares.
const POSTURE_PREFIX: &str = "Estate encryption: the existing estate";

/// Runs `install --no-encrypt` in the scratch tree until a line starting with
/// `until` is on stdout, or the run ends, or `RUN_DEADLINE` passes. Then stops
/// it. Returns every line printed so far.
///
/// A reader thread forwards stdout lines so the wait can be bounded: a run that
/// prints nothing in time is stopped and reported by its lines, not left to hang
/// the suite.
fn run_install(scratch: &Scratch, until: &str) -> Vec<String> {
    run_install_with(scratch, &[], until)
}

/// Makes the default estate exist the way the product's own install writes it
/// with no database: `install --no-encrypt` records the plaintext choice in the
/// estate manifest and prints DISABLED before any wiring, and the run is stopped
/// at that line. Returns the estate directory, which then holds the manifest.
fn plaintext_default_estate(scratch: &Scratch) -> PathBuf {
    let estate = scratch.default_estate_dir();
    std::fs::create_dir_all(&estate).expect("setup: create the default estate directory");
    let lines = run_install(scratch, DISABLED_PREFIX);
    assert!(
        lines.iter().any(|line| line.starts_with(DISABLED_PREFIX)),
        "setup: the first install must record the plaintext choice:\n{lines:#?}"
    );
    assert!(
        estate.join(ESTATE_MANIFEST).is_file(),
        "setup: the first install must write the estate manifest"
    );
    estate
}

/// The posture lines among `lines`, as text.
fn posture_lines(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).filter(|line| line.starts_with(POSTURE_PREFIX)).collect()
}

#[test]
fn a_dangling_link_at_the_estate_path_cannot_be_checked_and_the_manifest_is_unchanged() {
    let scratch = Scratch::new();
    let estate = plaintext_default_estate(&scratch);
    let database = estate.join(ESTATE_DATABASE);
    let manifest = estate.join(ESTATE_MANIFEST);
    let missing = scratch.data.join("no-such-estate.sqlite");
    std::os::unix::fs::symlink(&missing, &database).expect("setup: dangling link at the estate path");
    let manifest_before = std::fs::read(&manifest).expect("setup: read the estate manifest");

    let lines = run_install(&scratch, POSTURE_PREFIX);

    assert_eq!(
        posture_lines(&lines),
        vec![UNREADABLE_LINE],
        "install --no-encrypt must say the estate cannot be checked:\n{lines:#?}"
    );
    assert_eq!(
        std::fs::read(&manifest).expect("read the estate manifest after install"),
        manifest_before,
        "install --no-encrypt changed the estate manifest"
    );
    assert_eq!(
        std::fs::read_link(&database).expect("the estate path is still a link"),
        missing,
        "install --no-encrypt changed the estate path"
    );
}

#[test]
fn an_estate_file_that_reads_as_ciphertext_still_reports_already_encrypted() {
    let scratch = Scratch::new();
    let estate = plaintext_default_estate(&scratch);
    let database = estate.join(ESTATE_DATABASE);
    let manifest = estate.join(ESTATE_MANIFEST);
    // A stand-in for SQLCipher output: SQLCipher encrypts page 1, header
    // included, so the first 16 bytes never match the plaintext magic. The
    // classifier reads only those bytes, so this exercises the same path.
    std::fs::write(&database, vec![0xA5u8; 4096]).expect("setup: ciphertext stand-in");
    let manifest_before = std::fs::read(&manifest).expect("setup: read the estate manifest");

    let lines = run_install(&scratch, POSTURE_PREFIX);

    assert_eq!(
        posture_lines(&lines),
        vec![ENCRYPTED_LINE],
        "install --no-encrypt must keep the ENCRYPTED line for readable ciphertext:\n{lines:#?}"
    );
    assert_eq!(
        std::fs::read(&manifest).expect("read the estate manifest after install"),
        manifest_before,
        "install --no-encrypt changed the estate manifest"
    );
}
