// codechi:test zit
// fatal_line_tests.rs — the one fatal line the moot-mgr binary prints when it stops.
//
// The rule under test: every fatal line is
//     "moot-mgr: <context>: <detail with every known private path replaced by [private-path]>"
// where detail is the error's Display form. Redaction replaces known strings only: each
// path with its trailing separators trimmed, plus its ancestors (prefixes ending before a
// separator, never "", a bare separator or a drive root); each of those as written and
// Debug-escaped one, two and three times (an error that formats a path with `{:?}`, or nests
// such a reason in another `{:?}`, prints those forms); and each one's last component in
// curly quotes (Foundation names the blocking folder and quotes single names). A form made
// only of "." and ".." components is never matched. Forms are compared by their UTF-8 bytes,
// so NFC and NFD spellings of one name are both replaced. Longer variants are replaced first,
// so a path inside a longer path never leaves the longer one's tail behind.
//
// Vectors T1 to T7 and T9 to T12 are shared with the Swift port; test names are the R-14
// snake_case twins of the Swift names. This file holds the unit vectors, T1 to T6 and T9 to
// T12, which format text only. T7, a real failed resident-host start, is in
// tests/integration/fatal_line_tests.rs, and the tests that spawn the built binary (T8,
// T13 and T14; T8 and T13 are Rust only) are in tests/integration/fatal_line_binary_tests.rs. The backslash layers in
// T2 and T3 are written as raw strings so the text is exactly what one or two Debug escapes of
// `C:\Users\Jo Smith\estates` print; T9's curly quotes and apostrophe are literal characters.

use moot_mgr::fatal_line::{fatal_line, redact_known_paths, REDACTED_PATH};
use moot_mgr::manager::ManagerError;

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|p| p.to_string()).collect()
}

// MARK: - T1 to T5: redaction of known paths

/// T1: a path with spaces inside a detail is replaced whole, and the line carries the prefix
/// and the context.
#[test]
fn fatal_line_t1_replaces_path_with_spaces() {
    let line = fatal_line(
        "cannot open store",
        "open failed at /tmp/My Big Folder/stats.db: denied",
        &paths(&["/tmp/My Big Folder/stats.db"]),
    );
    assert_eq!(line, "moot-mgr: cannot open store: open failed at [private-path]: denied");
    assert_eq!(REDACTED_PATH, "[private-path]");
}

/// T2: a Windows path printed through one Debug escape (each backslash doubled) is replaced.
#[test]
fn fatal_line_t2_replaces_one_debug_escape() {
    let path = r"C:\Users\Jo Smith\estates";
    let text = r#"key at "C:\\Users\\Jo Smith\\estates\\db.key""#;
    let redacted = redact_known_paths(text, &paths(&[path]));
    assert_eq!(redacted, r#"key at "[private-path]\\db.key""#);
    for word in ["Users", "Jo", "Smith", "estates"] {
        assert!(!redacted.contains(word), "{word:?} leaked: {redacted}");
    }
}

/// T3: the same path through two Debug escapes (a reason nested in another `{:?}`) is replaced.
#[test]
fn fatal_line_t3_replaces_two_debug_escapes() {
    let path = r"C:\Users\Jo Smith\estates";
    let text = r#"reason: "C:\\\\Users\\\\Jo Smith\\\\estates""#;
    assert_eq!(redact_known_paths(text, &paths(&[path])), r#"reason: "[private-path]""#);
}

/// T4: a path that is a prefix of another known path does not leave the longer one's tail:
/// the longer variant is replaced first.
#[test]
fn fatal_line_t4_longest_path_first() {
    let redacted = redact_known_paths(
        "/h/Jo Smith/estates/db.key and /h/Jo Smith/x",
        &paths(&["/h/Jo Smith", "/h/Jo Smith/estates"]),
    );
    assert_eq!(redacted, "[private-path]/db.key and [private-path]/x");
}

/// T5: an empty path is skipped, a trailing separator is trimmed, and text with no known path
/// is unchanged.
#[test]
fn fatal_line_t5_skips_empty_and_trims_trailing_separator() {
    let known = paths(&["", "/a/b c/"]);
    assert_eq!(redact_known_paths("at /a/b c/x", &known), "at [private-path]/x");
    assert_eq!(redact_known_paths("no path here", &known), "no path here");
}

/// T9: Foundation's store-open failure names the first blocking ancestor and quotes single
/// folder names; the ancestor and both quoted names are replaced.
#[test]
fn fatal_line_t9_foundation_quoted_ancestor() {
    let known = paths(&["/tmp/q/Quill Harbor Vault/stats.db"]);
    let text = r"The file “Quill Harbor Vault” couldn’t be saved in the folder “q”. NSFilePath=/tmp/q/Quill Harbor Vault";
    assert_eq!(
        redact_known_paths(text, &known),
        r"The file [private-path] couldn’t be saved in the folder [private-path]. NSFilePath=[private-path]"
    );
}

/// T10: a drive root and bare separators are never forms, so text that shares only those with
/// a known path is unchanged.
#[test]
fn fatal_line_t10_drive_root_and_separators_never_forms() {
    let known = paths(&[r"C:\a b\c"]);
    assert_eq!(redact_known_paths(r"C:\x and \\srv", &known), r"C:\x and \\srv");
}

/// T11: an NFC and an NFD spelling of one folder name are two known paths, and each is
/// replaced in text that spells it its own way, whichever order the paths are listed in.
#[test]
fn fatal_line_t11_nfc_nfd_spellings_both_redacted() {
    let nfc = "/u/Caf\u{00E9} Quill Vault";
    let nfd = "/u/Cafe\u{0301} Quill Vault";
    for known in [paths(&[nfc, nfd]), paths(&[nfd, nfc])] {
        assert_eq!(redact_known_paths("/u/Cafe\u{0301} Quill Vault/x", &known), "[private-path]/x");
        assert_eq!(redact_known_paths("/u/Caf\u{00E9} Quill Vault/x", &known), "[private-path]/x");
    }
}

/// T12: a form made only of "." and ".." components ("." here) is never matched, so ordinary
/// dots stay, as do a quoted “..” and “.” (the kept ancestor "./x/.." ends in ".."); the
/// relative path itself is still replaced whole.
#[test]
fn fatal_line_t12_dot_components_never_forms() {
    let known = paths(&["./x/../Secret Rel Words/stats.sqlite"]);
    assert_eq!(redact_known_paths("a. b.. c", &known), "a. b.. c");
    assert_eq!(
        redact_known_paths("folder \u{201C}..\u{201D} and \u{201C}.\u{201D} here", &known),
        "folder \u{201C}..\u{201D} and \u{201C}.\u{201D} here"
    );
    assert_eq!(
        redact_known_paths("./x/../Secret Rel Words/stats.sqlite failed", &known),
        "[private-path] failed"
    );
}

// MARK: - T6: Display of ManagerError

/// T6: the fatal line prints the error's Display form, not its Debug form.
#[test]
fn fatal_line_t6_manager_error_display() {
    assert_eq!(ManagerError::NotStarted.to_string(), "manager not started");
    assert_eq!(ManagerError::InvalidRetention.to_string(), "invalid retention window");
    assert_eq!(
        ManagerError::Storage { reason: "x".to_string() }.to_string(),
        "storage error: x"
    );
}
