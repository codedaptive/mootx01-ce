// codechi:test zut
//! Table names from `sqlite_master` are quoted as identifiers and compared by bytes.

use crate::*;
use super::support::*;

// ─── Table names from sqlite_master are quoted as identifiers ──────────────

#[test]
fn sql_identifier_quoted_doubles_embedded_double_quotes() {
    assert_eq!(sql_identifier_quoted("drawers"), "\"drawers\"");
    assert_eq!(sql_identifier_quoted("a\"b"), "\"a\"\"b\"");
    assert_eq!(sql_identifier_quoted("\""), "\"\"\"\"");
    // Swift twin parity: a quote beside a combining mark or a Prepend character.
    assert_eq!(sql_identifier_quoted("a\"\u{301}b"), "\"a\"\"\u{301}b\"");
    assert_eq!(sql_identifier_quoted("a\u{600}\"b"), "\"a\u{600}\"\"b\"");
}

#[test]
fn a_table_name_containing_a_double_quote_is_counted() {
    let path = db_with_tables("quote-name", &[("a\"b", 3)]);
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    assert_eq!(count_rows(&conn, "a\"b").unwrap(), 3);
    let counts = all_table_counts(&path, None).unwrap();
    assert_eq!(counts.get("a\"b"), Some(&3));
}

/// The blinding case: unquoted, the crafted name turns the count query into
/// `SELECT COUNT(*) FROM "x" WHERE 0 --";`, which reports 0 for a table that
/// holds 3 rows, so a copy that lost those rows would still "match".
#[test]
fn a_crafted_table_name_cannot_blind_the_count_gate() {
    let crafted = "x\" WHERE 0 --";
    let path = db_with_tables("crafted-name", &[("x", 2), (crafted, 3)]);
    let counts = all_table_counts(&path, None).unwrap();
    assert_eq!(counts.get("x"), Some(&2));
    assert_eq!(counts.get(crafted), Some(&3), "{counts:?}");
}

/// A NUL byte in a `sqlite_master` name never reaches the count: SQLite
/// rejects the whole schema as malformed when the file is read, so the gate
/// fails closed before any name is spliced.
#[test]
fn a_table_name_containing_nul_fails_closed_at_the_schema() {
    let path = db_with_tables("nul-name", &[("ab", 2)]);
    {
        let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .unwrap();
        conn.execute_batch(
            "PRAGMA writable_schema = ON;
             UPDATE sqlite_master SET name = CAST(X'610062' AS TEXT) WHERE name = 'ab';
             PRAGMA writable_schema = OFF;",
        )
        .unwrap();
    }
    match all_table_counts(&path, None) {
        Err(MigrationError::Sqlite { detail, .. }) => {
            assert!(detail.contains("malformed database schema"), "{detail}")
        }
        other => panic!("a NUL in a table name must fail closed: {other:?}"),
    }
}

/// Two tables whose names differ only in an invalid UTF-8 byte versus U+FFFD.
/// A repairing decoder would read both as `a` + U+FFFD and never count
/// `a\xFF`; the enumeration must refuse the name. The DDL goes through
/// `sqlite3_exec` as raw bytes because a Rust `&str` cannot carry 0xFF.
#[test]
fn an_invalid_utf8_table_name_fails_closed() {
    let path = tmp_dir("utf8-name").join("names.sqlite");
    {
        let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .unwrap();
        let mut sql: Vec<u8> = Vec::new();
        for name in [&[0x61u8, 0xFF][..], &[0x61, 0xEF, 0xBF, 0xBD][..]] {
            let quoted = [&b"\""[..], name, &b"\""[..]].concat();
            sql.extend_from_slice(b"CREATE TABLE ");
            sql.extend_from_slice(&quoted);
            sql.extend_from_slice(b" (v INTEGER);");
            for i in 0..3 {
                sql.extend_from_slice(b"INSERT INTO ");
                sql.extend_from_slice(&quoted);
                sql.extend_from_slice(format!(" VALUES ({i});").as_bytes());
            }
        }
        let sql = std::ffi::CString::new(sql).unwrap();
        // SAFETY: `conn.handle()` is a live connection owned by `conn` for the
        // whole call, and `sql` is a NUL-terminated buffer that outlives it.
        let rc = unsafe {
            rusqlite::ffi::sqlite3_exec(
                conn.handle(),
                sql.as_ptr(),
                None,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(rc, rusqlite::ffi::SQLITE_OK, "test premise: both tables created");
    }
    match all_table_counts(&path, None) {
        Err(MigrationError::Sqlite { step, detail }) => {
            assert_eq!(step, "list tables");
            // rusqlite's text conversion failure, not a prepare or step error.
            assert!(detail.contains("utf-8") || detail.contains("UTF-8"), "{detail}");
        }
        other => panic!("an invalid UTF-8 table name must fail closed: {other:?}"),
    }
}

/// NFC `\u{E9}` and NFD `e\u{301}` are two tables with two counts: names are
/// compared by bytes, as SQLite keeps them.
#[test]
fn canonically_equivalent_table_names_are_counted_separately() {
    let (nfc, nfd) = ("\u{E9}", "e\u{301}");
    let path = db_with_tables("nfc-nfd", &[(nfc, 3), (nfd, 2)]);
    let counts = all_table_counts(&path, None).unwrap();
    assert_eq!(counts.len(), 2, "{counts:?}");
    assert_eq!(counts.get(nfc), Some(&3));
    assert_eq!(counts.get(nfd), Some(&2));
}

/// Differing names are listed in byte order, then the missing ones. Each name
/// is quoted for display (R-67), so the entries are set apart by quotes as well
/// as by spaces.
#[test]
fn the_mismatch_description_lists_names_in_byte_order() {
    let counts: std::collections::BTreeMap<String, i64> =
        [("a", 1), ("a!", 1), ("b", 1)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let other: std::collections::BTreeMap<String, i64> =
        [("a", 9), ("a!", 9), ("b", 9), ("z", 1), ("z!", 1)]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
    assert_eq!(
        table_counts_description(&counts, &other),
        "3 tables; differing: \"a\"=1 \"a!\"=1 \"b\"=1 \"z\"=absent \"z!\"=absent"
    );
}

/// An index renamed from its NFC spelling to its NFD one in the copy is a
/// different schema object, and the gate must say so.
#[test]
fn a_canonically_equivalent_index_rename_fails_verification() {
    let (nfc, nfd) = ("\u{E9}", "e\u{301}");
    // The four headline tables the gate's last layer counts, so only the
    // schema comparison can fail.
    let source = db_with_tables(
        "nfc-nfd-index",
        &[("t", 2), ("drawers", 1), ("kg_facts", 1), ("tunnels", 1), ("recall_trace", 1)],
    );
    sqlite_open_v2(&source, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap()
        .execute_batch(&format!("CREATE INDEX \"{nfc}\" ON t(v);"))
        .unwrap();
    let copy = source.with_file_name("copy.sqlite");
    export_encrypted_copy(&source, &copy, &KEY).unwrap();
    {
        let conn = open_raw(&copy, Some(&KEY)).unwrap();
        exec(&conn, &format!("DROP INDEX \"{nfc}\"; CREATE INDEX \"{nfd}\" ON t(v);"), "rename")
            .unwrap();
    }
    match verify_encrypted_copy(&source, &copy, &KEY) {
        Err(MigrationError::VerificationFailed { source, .. }) => {
            // The schema layer caught it, not a later one.
            assert!(source.contains("missing from copy:"), "{source}");
            assert!(!copy.exists(), "a failed copy is removed")
        }
        other => panic!("an NFC-to-NFD index rename must fail verification: {other:?}"),
    }
}
