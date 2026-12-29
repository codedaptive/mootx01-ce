// codechi:test zut
//! The export destination path: SQL quoting and non-UTF-8 names.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;
#[cfg(unix)]
use std::path::Path;

// ─── Destination path and quoting ────────────────────────────────────────

/// `sql_quoted` takes a `&str` and doubles every single quote inside the
/// literal.
#[test]
fn sql_quoted_takes_a_str_and_doubles_single_quotes() {
    assert_eq!(sql_quoted("a'b"), "'a''b'");
    assert_eq!(sql_quoted(""), "''");
    assert_eq!(sql_quoted("''"), "''''''");
    // Swift twin parity (`pathQuoterDoublesEverySingleQuote`): a quote beside a
    // combining mark or a Prepend character is doubled.
    assert_eq!(sql_quoted("a'\u{301}b"), "'a''\u{301}b'");
    assert_eq!(sql_quoted("a\u{600}'b"), "'a\u{600}''b'");
    assert_eq!(sql_quoted("a\u{600}"), "'a\u{600}'");
}

/// A destination whose name has a single quote followed by a combining mark
/// exports: the quote is doubled in the ATTACH literal, so the statement
/// parses and the copy is written there. Swift twin:
/// `aDestinationWithAQuoteBeforeACombiningMarkExports`.
#[test]
fn export_writes_a_destination_with_a_quote_before_a_combining_mark() {
    let dir = tmp_dir("quote-combining");
    let source = make_plaintext_estate(&dir, 3);
    let destination = dir.join("x'\u{301}s.sqlite");
    export_encrypted_copy(&source, &destination, &KEY).expect("the export must succeed");
    assert!(destination.is_file(), "the copy must exist at the destination");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Sorted entry names in `dir`, as raw bytes, so a lossy name cannot hide an
/// entry from the comparison.
#[cfg(unix)]
fn directory_entry_names(dir: &Path) -> Vec<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    let mut names: Vec<Vec<u8>> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().as_bytes().to_vec())
        .collect();
    names.sort();
    names
}

/// A destination whose name is not valid UTF-8 is refused before anything is
/// created or deleted. A lossy conversion (`display()`) would replace the bad
/// byte with U+FFFD and ATTACH a different file beside the estate; the
/// directory-entry check catches that.
///
/// APFS rejects a non-UTF-8 name with EILSEQ, so on macOS the pre-created file
/// cannot exist and the survival check is skipped there. The survival check runs
/// only where the filesystem accepts the name (ext4), which `make check-linux`
/// covers: it runs this crate's tests in Linux containers. The directory-entry
/// check and the exact error run on every filesystem.
#[cfg(unix)]
#[test]
fn export_refuses_a_non_utf8_destination_before_creating_anything() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = tmp_dir("non-utf8-destination");
    let source = make_plaintext_estate(&dir, 3);
    let destination = dir.join(OsStr::from_bytes(b"dest\xff.db"));

    // Try to pre-create the destination, and remember whether it took.
    let precreated = std::fs::write(&destination, b"keep").is_ok();

    let entries_before = directory_entry_names(&dir);
    let result = export_encrypted_copy(&source, &destination, &KEY);
    let entries_after = directory_entry_names(&dir);

    // Every check runs, so one run reports every failure.
    let mut failures: Vec<String> = Vec::new();
    let expected = Err(MigrationError::Sqlite {
        step: "attach".into(),
        detail: "the destination path is not valid UTF-8".into(),
    });
    if result != expected {
        failures.push(format!("export result: expected {expected:?}, got {result:?}"));
    }
    if entries_after != entries_before {
        failures.push(format!(
            "directory entries changed: before {entries_before:?}, after {entries_after:?}"
        ));
    }
    if precreated {
        match std::fs::read(&destination) {
            Ok(bytes) if bytes == b"keep" => {}
            other => failures.push(format!("pre-created destination changed: {other:?}")),
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
