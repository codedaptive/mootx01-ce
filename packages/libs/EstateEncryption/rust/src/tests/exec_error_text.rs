// codechi:test zut
//! Error text from `exec` and from a failed ATTACH: SQLite's message, never the SQL or the key (ER-1).

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

// ─── Error text from `exec` (ER-1) ───────────────────────────────────────────

/// ER-1: `exec` reports SQLite's own message for a failed statement, and that
/// message never carries the SQL. The statement is a misspelled keyword followed
/// by a hex literal standing in for key material. SQLite's message names only
/// the token it stopped at, so the detail holds neither the rest of the
/// statement nor the literal.
#[test]
fn exec_reports_sqlites_message_and_never_the_sql() {
    let conn = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    let result = exec(&conn, "SELEC x'deadbeef';", "probe");
    if let Err(MigrationError::Sqlite { detail, .. }) = &result {
        assert!(
            !detail.contains("deadbeef"),
            "the SQL reached the error detail: {detail}"
        );
    }
    assert_eq!(
        result,
        Err(MigrationError::Sqlite {
            step: "probe".into(),
            detail: "near \"SELEC\": syntax error".into(),
        })
    );
}

/// ER-1 (SPEC § 12): a destination path holding a NUL. The ATTACH statement
/// spells the path as a string literal and the key after it. SQLite stops
/// reading the statement at the NUL, so the failure lands inside the path
/// literal, before the key, and the key reaches neither the error nor its
/// Display or Debug text. SQLite quotes the token as the statement spells it,
/// so a single quote before the NUL appears doubled; Swift refuses the same
/// paths with the same text (`aDestinationWithANulIsRefusedAndLeaksNoKey`).
/// The destination is never created: the failed export removes it, and the
/// NUL makes that removal a no-op.
#[test]
fn export_refuses_a_destination_with_a_nul_and_leaks_no_key() {
    let dir = tmp_dir("nul-attach");
    let source = make_plaintext_estate(&dir, 3);
    let hex = key_hex(&KEY);
    for (name, spelled) in [
        ("a\0b.sqlite", "a"),
        ("it's\0b.sqlite", "it''s"),
        // A Prepend character before the NUL stays in the quoted token.
        ("x\u{600}\0b.sqlite", "x\u{600}"),
        // A quote followed by a combining mark is doubled.
        ("it'\u{301}s\0b.sqlite", "it''\u{301}s"),
    ] {
        let destination = dir.join(name);
        let err = export_encrypted_copy(&source, &destination, &KEY)
            .expect_err("a NUL in the destination must fail the ATTACH");
        assert!(!format!("{err}").contains(&hex), "key hex in Display: {err}");
        assert!(!format!("{err:?}").contains(&hex), "key hex in Debug: {err:?}");
        let prefix = dir.join(spelled).to_str().unwrap().to_string();
        assert_eq!(
            err,
            MigrationError::Sqlite {
                step: "attach".into(),
                detail: format!("unrecognized token: \"'{}\"", escaped_for_display(&prefix)),
            }
        );
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["estate.sqlite".to_string()], "only the source may remain");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
