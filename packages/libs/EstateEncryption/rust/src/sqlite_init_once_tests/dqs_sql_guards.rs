// codechi:test zut
//! S-74: double-quoted string literals are off for DML and DDL after every open, while
//! single-quoted SQL and quoted identifiers still work.

use crate::*;
use super::support::*;
use crate::test_support::Scratch;

// ─────────────────────────────────────────────────────────────────────────────
// S-74: double-quoted string literals (DQS) are off after every successful open
// ─────────────────────────────────────────────────────────────────────────────

/// The SQLite text for a double-quoted name that matches no column once DQS is off.
const NO_SUCH_COLUMN_DQS_PROBE: &str = "no such column: dqs_probe";

/// Three independent opens through the public entry point: one in-memory database and two
/// fresh files in `dir`. These are the same three opens the Swift twin runs. DQS is a
/// per-connection setting, so each open must disable it on its own; the state of one open
/// never stands in for another.
fn independent_opens(dir: &Scratch) -> Vec<(String, Connection)> {
    vec![
        ("memory".to_owned(), open_connection("memory", ":memory:")),
        (
            "file one".to_owned(),
            open_connection("file one", dir.0.join("one.sqlite")),
        ),
        (
            "file two".to_owned(),
            open_connection("file two", dir.0.join("two.sqlite")),
        ),
    ]
}

/// Asserts that `outcome` is the refusal of a double-quoted name by SQLite's unknown-column
/// error: primary code SQLITE_ERROR and its diagnostic naming `dqs_probe`. A success means
/// SQLite read the name as a string literal, which is the behaviour this change removes. Any
/// other failure refused the statement for a different reason, so it does not count.
fn assert_refused_as_unknown_column<T: std::fmt::Debug>(label: &str, outcome: rusqlite::Result<T>) {
    match outcome {
        Err(rusqlite::Error::SqliteFailure(err, Some(message)))
        | Err(rusqlite::Error::SqlInputError {
            error: err,
            msg: message,
            ..
        }) => {
            assert_eq!(
                i32::from(err.extended_code) & 0xff,
                rusqlite::ffi::SQLITE_ERROR,
                "{label}: refused, but not with the primary code SQLITE_ERROR"
            );
            // Modern SQLite quotes the unknown identifier and supplies a DQS-specific
            // hint; rusqlite may expose it as SqlInputError with the SQL token offset.
            assert!(
                message == NO_SUCH_COLUMN_DQS_PROBE
                    || message == "no such column: \"dqs_probe\" - should this be a string literal in single-quotes?",
                "{label}: refused, but not as the unknown dqs_probe column: {message}"
            );
        }
        Err(other) => {
            panic!("{label}: refused with an error other than the unknown column: {other}")
        }
        Ok(value) => panic!(
            "{label}: accepted the double-quoted name as a string literal and returned {value:?}"
        ),
    }
}

/// D1 (DML): every independent open refuses `SELECT "dqs_probe"`. With DQS on, the
/// double-quoted name reads as the string `dqs_probe`; with DML DQS off, it names a column
/// that does not exist.
#[test]
fn dqs_dml_refuses_double_quoted_literal_on_every_open() {
    let dir = Scratch::new("dqs-dml");
    for (label, conn) in independent_opens(&dir) {
        let outcome = conn.query_row("SELECT \"dqs_probe\"", [], |row| row.get::<_, String>(0));
        assert_refused_as_unknown_column(&label, outcome);
    }
}

/// D2 (DDL): every independent open refuses a double-quoted literal in a CHECK constraint, and
/// the refused CREATE leaves no table. The vector is CHECK, not DEFAULT: SQLite's grammar reads
/// a double-quoted DEFAULT as a string literal whatever the DDL flag says, so a DEFAULT vector
/// would pass with DQS off.
#[test]
fn dqs_ddl_refuses_double_quoted_literal_in_check_on_every_open() {
    let dir = Scratch::new("dqs-ddl");
    for (label, conn) in independent_opens(&dir) {
        let outcome = conn.execute("CREATE TABLE dqs_check (a, CHECK (a = \"dqs_probe\"))", []);
        assert_refused_as_unknown_column(&label, outcome);
        let tables: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'dqs_check'",
                [],
                |row| row.get(0),
            )
            .unwrap_or_else(|e| panic!("{label}: the table count query failed: {e}"));
        assert_eq!(
            tables, 0,
            "{label}: the refused CREATE left {tables} table(s)"
        );
    }
}

/// G1 (guard): single-quoted values and quoted table and column identifiers still insert and
/// read back the same row on every open. A quoted identifier is not a double-quoted string
/// literal, and DQS turns off only the latter, so a change that turns off more than that fails
/// here.
#[test]
fn dqs_guard_single_quotes_and_quoted_identifiers_still_work() {
    let dir = Scratch::new("dqs-guard");
    for (label, conn) in independent_opens(&dir) {
        conn.execute(
            "CREATE TABLE \"quoted table\" (\"quoted column\" TEXT, \"quoted number\" INTEGER)",
            [],
        )
        .unwrap_or_else(|e| panic!("{label}: the quoted CREATE TABLE was refused: {e}"));
        conn.execute(
            "INSERT INTO \"quoted table\" (\"quoted column\", \"quoted number\") \
             VALUES ('single-quoted', 7)",
            [],
        )
        .unwrap_or_else(|e| panic!("{label}: the single-quoted INSERT was refused: {e}"));
        let (text, number): (String, i64) = conn
            .query_row(
                "SELECT \"quoted column\", \"quoted number\" FROM \"quoted table\" \
                 WHERE \"quoted column\" = 'single-quoted'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap_or_else(|e| panic!("{label}: the quoted SELECT failed: {e}"));
        assert_eq!(text, "single-quoted", "{label}: the text column differs");
        assert_eq!(number, 7, "{label}: the integer column differs");
    }
}

/// G2 (guard): an ordinary open failure stays an inner `Err` after a successful
/// initialization. The folder of the path does not exist and the flags do not create it, so
/// SQLite reports `CannotOpen` and the outer result is `Ok`.
#[test]
fn dqs_guard_ordinary_open_failure_stays_inner() {
    let dir = Scratch::new("dqs-open-fail");
    let path = dir.0.join("missing-folder").join("never.sqlite");
    let outer = sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("the initialization succeeds, so the outer result is Ok");
    match outer {
        Err(rusqlite::Error::SqliteFailure(err, _)) => assert_eq!(
            err.code,
            rusqlite::ErrorCode::CannotOpen,
            "the open of a missing folder failed with the wrong code"
        ),
        Err(other) => panic!("the open failed with an error other than SQLite's: {other}"),
        Ok(_) => panic!("the open of a missing folder succeeded"),
    }
    assert!(!path.exists(), "a failed open created {}", path.display());
}
