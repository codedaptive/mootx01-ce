// codechi:test zut
//! Quoted and escaped list entries (R-67) in count descriptions and integrity findings.

use crate::*;
use super::support::*;

// ─── Quoted and escaped list entries (R-67) ───────────────────────────────────

/// R-67: a table name holding a space and `=` cannot pose as two entries. One
/// table `a=1 b` with 2 rows, and two tables `a` (1 row) and `b` (2 rows), both
/// describe as the bare differing-parts text `a=1 b=2`. Quoting keeps the two
/// apart, in the parts and in the full text.
#[test]
fn table_counts_description_quotes_a_name_with_space_and_equals() {
    use std::collections::BTreeMap;
    let counts_of = |pairs: &[(&str, i64)]| -> BTreeMap<String, i64> {
        pairs.iter().map(|(name, n)| (name.to_string(), *n)).collect()
    };
    let collided = table_counts_description(
        &counts_of(&[("a=1 b", 2)]),
        &counts_of(&[("a=1 b", 3)]),
    );
    let split = table_counts_description(
        &counts_of(&[("a", 1), ("b", 2)]),
        &counts_of(&[("a", 0), ("b", 0)]),
    );
    assert_eq!(collided, "1 tables; differing: \"a=1 b\"=2");
    assert_eq!(split, "2 tables; differing: \"a\"=1 \"b\"=2");
    let parts = |text: &str| text.split_once("differing: ").map(|(_, p)| p.to_owned());
    assert_ne!(parts(&collided), parts(&split), "{collided} vs {split}");
}

/// R-67: each integrity finding is quoted for display, and the escape is applied
/// once. An empty result reads `no result rows`; otherwise each finding is
/// quoted and the entries are joined by `; `. The error built from that text
/// through the private `sqlite_error_escaped_detail` (the constructor
/// `assert_integrity` uses: it escapes the step and takes a detail that is
/// already display-safe) carries the same text, with no `\\u{` and no `\\"`
/// doubling.
#[test]
fn integrity_findings_description_quotes_each_finding_escaped_once() {
    let findings: Vec<String> = vec![
        "row 1 missing from index i; x".to_string(),
        "b\u{1B}".to_string(),
    ];
    let expected = "\"row 1 missing from index i; x\"; \"b\\u{001B}\"";
    let described = integrity_findings_description(&findings);
    assert_eq!(described, expected);
    assert_eq!(integrity_findings_description(&[]), "no result rows");

    let err = sqlite_error_escaped_detail("integrity_check", described.as_str());
    let shown = err.to_string();
    assert!(shown.contains(expected), "{shown}");
    assert!(!shown.contains("\\\\u{"), "escaped twice: {shown}");
    assert!(!shown.contains("\\\\\""), "quote escaped twice: {shown}");
    match err {
        MigrationError::Sqlite { step, detail } => {
            assert_eq!(step, "integrity_check");
            assert_eq!(detail, expected);
        }
        other => panic!("an integrity failure is a sqlite error: {other:?}"),
    }
}

/// R-67 (ruling): integrity findings are display text, quoted and escaped once
/// by `integrity_findings_description`, and `assert_integrity` stores that text
/// as the detail without escaping it again (`sqlite_error_escaped_detail`
/// escapes only the step). The index `i<ESC>x` is defined on column `w` while
/// its b-tree was built on `v`, so `integrity_check` reports rows missing
/// from it. The error must be built with `sqlite_error_escaped_detail`: built
/// with `sqlite_error`, the detail would be escaped a second time, so `\u{`
/// would read `\\u{`, and this test fails.
#[test]
fn assert_integrity_escapes_each_finding_once() {
    let dir = tmp_dir("integrity-escape");
    let path = dir.join("corrupt.sqlite");
    {
        let conn = open_raw(&path, None).unwrap();
        exec(
            &conn,
            "CREATE TABLE t (v INTEGER, w INTEGER);
             INSERT INTO t VALUES (0, 10);
             INSERT INTO t VALUES (1, 11);
             INSERT INTO t VALUES (2, 12);
             CREATE INDEX \"i\u{1B}x\" ON t(v);",
            "create",
        )
        .unwrap();
        // writable_schema re-points the stored definition without rebuilding the
        // index b-tree, which is the corruption the check must see.
        exec(
            &conn,
            "PRAGMA writable_schema = ON;
             UPDATE sqlite_master SET sql = 'CREATE INDEX \"i\u{1B}x\" ON t(w)'
                 WHERE name = 'i\u{1B}x';
             PRAGMA writable_schema = OFF;",
            "patch",
        )
        .unwrap();
    }

    // The raw findings come from a separate read of the same check.
    let raw: Vec<String> = {
        let conn = open_raw(&path, None).unwrap();
        let mut stmt = conn.prepare("PRAGMA integrity_check;").unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<String>, _>>()
            .unwrap()
    };
    assert!(!raw.is_empty(), "test premise: the corrupt index produces findings");
    let raw_escapes = raw.concat().matches('\u{1B}').count();
    assert!(raw_escapes > 0, "test premise: a finding carries a raw ESC: {raw:?}");

    match assert_integrity(&path, None).unwrap_err() {
        MigrationError::Sqlite { step, detail } => {
            assert_eq!(step, "integrity_check", "step: {step}");
            assert_eq!(detail, integrity_findings_description(&raw), "detail: {detail}");
            assert!(detail.contains("missing from index i\\u{001B}x"), "detail: {detail}");
            assert!(!detail.contains("\\\\u{"), "escaped twice: {detail}");
            assert!(!detail.contains('\u{1B}'), "raw ESC: {detail:?}");
            // One output escape per raw ESC: each finding is escaped exactly once.
            assert_eq!(detail.matches("\\u{001B}").count(), raw_escapes, "detail: {detail}");
        }
        other => panic!("a corrupt index is a sqlite error: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}
