// codechi:test rit
//! commands/pending_notice_line_tests.rs — tests of `pending_notice_line`.

use genius_locus_kit::{EstateOpenPosture, EstateOpenPostureKind};

use super::pending_notice_line;

/// The line names the command and carries the library's full wording, so the
/// Rust port prints the text the Swift port prints.
#[test]
fn a_pending_open_names_the_command_and_the_library_notice() {
    let pending = EstateOpenPosture { kind: EstateOpenPostureKind::ExistingPlaintext, encryption_pending: true };
    assert_eq!(
        pending_notice_line("drain", &pending).as_deref(),
        Some("mootx01 drain: encryption pending: run mootx01 upgrade")
    );
    assert_eq!(
        pending_notice_line("dream", &pending).as_deref(),
        Some("mootx01 dream: encryption pending: run mootx01 upgrade")
    );
}

/// Nothing is named for an open with nothing pending, whatever its kind.
#[test]
fn an_open_with_nothing_pending_names_nothing() {
    let clear = EstateOpenPosture { kind: EstateOpenPostureKind::ExistingPlaintext, encryption_pending: false };
    assert_eq!(pending_notice_line("serve", &clear), None);
    let encrypted = EstateOpenPosture { kind: EstateOpenPostureKind::ExistingEncrypted, encryption_pending: false };
    assert_eq!(pending_notice_line("serve", &encrypted), None);
}
