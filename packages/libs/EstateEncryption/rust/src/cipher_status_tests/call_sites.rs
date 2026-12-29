// codechi:test zut
//! V6 to V8: the two call sites, through the seam.

use crate::*;
use super::support::*;
use crate::test_support::{entry_names, plaintext_source, Scratch};

// ─────────────────────────────────────────────────────────────────────────────
// V6 to V8: the two call sites, through the seam
// ─────────────────────────────────────────────────────────────────────────────

/// V6: with the seam at `0`, `open_raw` with a valid key refuses with `CipherInactive` for
/// `main`. The connection is dropped on the refusal, and nothing was written: the path is
/// absent or zero bytes, and no `-wal`, `-shm` or `-journal` sibling exists.
#[test]
fn open_raw_refuses_and_writes_nothing_when_the_cipher_reports_inactive() {
    let scratch = Scratch::new("v6");
    let path = scratch.path().join("estate.sqlite");

    let result = with_cipher_status_override(Some("0".to_string()), || open_raw(&path, Some(&KEY)));

    let mut failures: Vec<String> = Vec::new();
    match result {
        Ok(_) => failures.push("open_raw returned a connection while the cipher status was 0".to_string()),
        Err(e) => {
            if e != inactive("main") {
                failures.push(format!("expected {:?}, got {e:?}", inactive("main")));
            }
        }
    }
    failures.extend(nothing_written(&path));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V7: a plaintext source with one table and rows; with the seam at `0`,
/// `export_encrypted_copy` refuses with `CipherInactive` for `encrypted` (the schema the
/// destination is attached as). The destination and its `-wal`, `-shm` and `-journal` are
/// absent, the source bytes and the directory listing are unchanged, and the error carries
/// no key hex.
#[test]
fn export_refuses_and_leaves_nothing_when_the_encrypted_schema_reports_inactive() {
    let scratch = Scratch::new("v7");
    let source = plaintext_source(scratch.path());
    let destination = scratch.path().join("export.sqlite");
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = with_cipher_status_override(Some("0".to_string()), || {
        export_encrypted_copy(&source, &destination, &KEY)
    });

    let mut failures: Vec<String> = Vec::new();
    let expected: MigrationResult<()> = Err(inactive("encrypted"));
    if result != expected {
        failures.push(format!("expected {expected:?}, got {result:?}"));
    }
    if let Err(e) = &result {
        let whole = key_hex(&KEY);
        for text in [e.to_string(), format!("{e:?}")] {
            if text.contains(&whole) {
                failures.push(format!("full key hex in {text}"));
            }
        }
    }
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let leftover = with_suffix(&destination, suffix);
        if leftover.exists() {
            failures.push(format!("left {}", leftover.display()));
        }
    }
    if std::fs::read(&source).unwrap() != source_before {
        failures.push("the source file bytes changed".to_string());
    }
    let entries_after = entry_names(scratch.path());
    if entries_after != entries_before {
        failures.push(format!(
            "the directory changed: before {entries_before:?}, after {entries_after:?}"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V8: with the seam at `1`, `open_raw` with the same key and a fresh path succeeds, so the
/// seam is the only thing that changed between this test and V6. The check also passes on
/// the returned connection under the same seam.
#[test]
fn open_raw_keyed_succeeds_when_the_cipher_reports_active() {
    let scratch = Scratch::new("v8");
    let path = scratch.path().join("estate.sqlite");

    with_cipher_status_override(Some("1".to_string()), || {
        let conn = open_raw(&path, Some(&KEY)).expect("a keyed open succeeds while the seam says 1");
        assert_eq!(require_cipher_active(&conn, "main"), Ok(()));
    });
}

/// V8, seam direction: with the seam at `1`, the query is skipped and the seam decides, so
/// an unkeyed connection (which the live engine answers `0`, V5) passes. This proves the
/// seam replaces the query rather than adding to it. Not a separate vector in the contract;
/// the seam (Rust `with_cipher_status_override`, INTERFACE Seams) skips the query.
#[test]
fn the_seam_at_one_decides_without_running_the_query() {
    let scratch = Scratch::new("v8-skip");
    let path = scratch.path().join("estate.sqlite");
    let conn = open_raw(&path, None).expect("an unkeyed open succeeds");
    assert_eq!(require_cipher_active(&conn, "main"), Err(inactive("main")));

    let under_seam = with_cipher_status_override(Some("1".to_string()), || {
        require_cipher_active(&conn, "main")
    });
    assert_eq!(under_seam, Ok(()));

    // The seam is restored on return: the live answer is back.
    assert_eq!(require_cipher_active(&conn, "main"), Err(inactive("main")));
}
