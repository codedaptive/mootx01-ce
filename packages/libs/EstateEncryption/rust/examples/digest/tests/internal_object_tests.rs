use super::*;

#[test]
fn known_internal_reserved_objects_are_skipped_not_rejected() {
    let cases = [
        // sqlite_sequence is not here: the forged row leaves the loaded table
        // named `s`, and the real one is covered by the AUTOINCREMENT fixtures.
        ("table", "sqlite_stat1", Some("CREATE TABLE sqlite_stat1(tbl,idx,stat)")),
        (
            "table",
            "sqlite_stat4",
            Some("CREATE TABLE sqlite_stat4(tbl,idx,neq,nlt,ndlt,sample)"),
        ),
        ("index", "sqlite_autoindex_s_1", None),
        ("index", "sqlite_autoindex_zz", None),
    ];
    for (kind, name, sql) in cases {
        let conn = forged_row_db(kind, name, sql);
        let digest = estate_digest(&conn)
            .unwrap_or_else(|e| panic!("{kind} {name} is internal and must digest: {e}"));
        assert_eq!(digest.schema.0, 0, "{kind} {name} is skipped, not folded");
    }
}

#[test]
fn unknown_reserved_objects_make_the_digest_fail() {
    let table_sql = |n: &str| Some(format!("CREATE TABLE {n}(tbl,idx,stat)"));
    let cases: Vec<(&str, &str, Option<String>)> = vec![
        // The historical stat2 and stat3 shapes are rejected (see
        // known_internal_object), as is each canonical name with another sql.
        (
            "table",
            "sqlite_stat2",
            Some("CREATE TABLE sqlite_stat2(tbl,idx,sampleno,sample)".into()),
        ),
        (
            "table",
            "sqlite_stat3",
            Some("CREATE TABLE sqlite_stat3(tbl,idx,neq,nlt,ndlt,sample)".into()),
        ),
        ("table", "sqlite_stat2", table_sql("sqlite_stat2")),
        ("table", "sqlite_stat3", table_sql("sqlite_stat3")),
        ("table", "sqlite_stat4", Some("CREATE TABLE sqlite_stat4(tbl,idx,stat)".into())),
        ("table", "sqlite_sequence", Some("CREATE TABLE sqlite_sequence(name,seq,secret)".into())),
        ("table", "sqlite_sequence", Some("create table sqlite_sequence(name,seq)".into())),
        ("table", "sqlite_sequence", Some("CREATE TABLE sqlite_sequence(name,seq) ".into())),
        ("table", "sqlite_sequence", None),
        ("table", "sqlite_stat5", table_sql("sqlite_stat5")),
        ("table", "sqlite_stat10", table_sql("sqlite_stat10")),
        ("table", "SQLITE_STAT1", table_sql("SQLITE_STAT1")),
        ("table", "SQLITE_SEQUENCE", table_sql("SQLITE_SEQUENCE")),
        ("table", "sqlite_", table_sql("sqlite_")),
        ("view", "sqlite_sequence", Some("CREATE VIEW sqlite_sequence AS SELECT 1".into())),
        ("index", "sqlite_stat1", None),
        ("table", "sqlite_autoindex_s_1", table_sql("sqlite_autoindex_s_1")),
        (
            "index",
            "sqlite_autoindex_s_1",
            Some("CREATE INDEX sqlite_autoindex_s_1 ON s(tbl)".into()),
        ),
        ("index", "sqlite_autoindexs", None),
        ("index", "SQLITE_AUTOINDEX_s_1", None),
        ("trigger", "sqlite_sequence", None),
    ];
    for (kind, name, sql) in cases {
        let conn = forged_row_db(kind, name, sql.as_deref());
        let err = estate_digest(&conn)
            .expect_err(&format!("{kind} {name} is not a known internal object"));
        assert!(
            err.to_string().contains(name),
            "the error for {kind} {name} must name it: {err}"
        );
    }
}

#[test]
fn known_internal_object_matches_only_the_exact_internal_shapes() {
    use ValueRef::{Blob, Integer, Null, Text};
    let seq = SQLITE_SEQUENCE_SQL;
    let stat1 = SQLITE_STAT1_SQL;
    let stat4 = SQLITE_STAT4_SQL;
    let yes: [(&[u8], &[u8], ValueRef, ValueRef); 5] = [
        (b"table", b"sqlite_sequence", Text(b"sqlite_sequence"), Text(seq)),
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Text(stat1)),
        (b"table", b"sqlite_stat4", Text(b"sqlite_stat4"), Text(stat4)),
        (b"index", b"sqlite_autoindex_t_1", Text(b"t"), Null),
        (b"index", b"sqlite_autoindex_", Text(b"t"), Null),
    ];
    for (kind, name, tbl_name, sql) in yes {
        assert!(
            known_internal_object(kind, name, tbl_name, sql),
            "{} {} must be internal",
            String::from_utf8_lossy(kind),
            String::from_utf8_lossy(name)
        );
    }
    let no: [(&[u8], &[u8], ValueRef, ValueRef); 20] = [
        (b"view", b"sqlite_sequence", Text(b"sqlite_sequence"), Text(seq)),
        (b"table", b"SQLITE_SEQUENCE", Text(b"SQLITE_SEQUENCE"), Text(seq)),
        // Right name, wrong definition: another column, a trailing space, another case.
        (b"table", b"sqlite_sequence", Text(b"sqlite_sequence"), Text(b"CREATE TABLE sqlite_sequence(name,seq,secret)")),
        (b"table", b"sqlite_sequence", Text(b"sqlite_sequence"), Text(b"CREATE TABLE sqlite_sequence(name,seq) ")),
        (b"table", b"sqlite_sequence", Text(b"sqlite_sequence"), Text(b"create table sqlite_sequence(name,seq)")),
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Text(b"CREATE TABLE sqlite_stat1(tbl,idx,stat,secret)")),
        (b"table", b"sqlite_stat4", Text(b"sqlite_stat4"), Text(b"CREATE TABLE sqlite_stat4(payload)")),
        // The definition of another internal table under this name.
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Text(stat4)),
        // Not text: NULL, BLOB and INTEGER sql never match.
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Null),
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Blob(stat1)),
        (b"table", b"sqlite_stat1", Text(b"sqlite_stat1"), Integer(1)),
        // tbl_name is not the table's own name, or not text.
        (b"table", b"sqlite_stat1", Text(b"a"), Text(stat1)),
        (b"table", b"sqlite_stat1", Null, Text(stat1)),
        (b"table", b"sqlite_stat1", Blob(b"sqlite_stat1"), Text(stat1)),
        // Names that are not internal at all, or are the legacy shapes.
        (b"table", b"sqlite_stat2", Text(b"sqlite_stat2"), Text(b"CREATE TABLE sqlite_stat2(tbl,idx,sampleno,sample)")),
        (b"table", b"sqlite_stat3", Text(b"sqlite_stat3"), Text(b"CREATE TABLE sqlite_stat3(tbl,idx,neq,nlt,ndlt,sample)")),
        (b"table", b"sqlite_stat5", Text(b"sqlite_stat5"), Text(stat1)),
        (b"index", b"sqlite_stat1", Text(b"t"), Null),
        (b"index", b"sqlite_autoindex_t_1", Text(b"t"), Text(b"CREATE INDEX x ON t(a)")),
        (b"index", b"sqlite_autoindex", Text(b"t"), Null),
    ];
    for (kind, name, tbl_name, sql) in no {
        assert!(
            !known_internal_object(kind, name, tbl_name, sql),
            "{} {} ({tbl_name:?}, {sql:?}) must not be internal",
            String::from_utf8_lossy(kind),
            String::from_utf8_lossy(name)
        );
    }
}

#[test]
fn unknown_reserved_object_error_escapes_the_name_for_display() {
    let conn = forged_row_db("table", "sqlite_x\u{202e}y", Some("CREATE TABLE s(tbl)"));
    let message = estate_digest(&conn)
        .expect_err("sqlite_x<RLO>y is reserved and not internal")
        .to_string();
    assert!(
        message.contains("sqlite_x\\u{202E}y"),
        "the bidi override must print escaped: {message}"
    );
    assert!(
        !message.contains('\u{202e}'),
        "the raw bidi override must not reach the message: {message}"
    );
}

#[test]
fn unique_column_autoindex_is_skipped_and_the_table_digests() {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch("CREATE TABLE u(k UNIQUE, v); INSERT INTO u VALUES (1, 'a');")
        .expect("build unique fixture");
    let autoindexes: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'sqlite_autoindex_u_1';",
            [],
            |r| r.get(0),
        )
        .expect("count autoindex");
    assert_eq!(autoindexes, 1, "fixture precondition: UNIQUE creates an autoindex");
    let digest = estate_digest(&conn).expect("estate digest");
    assert_eq!(digest.schema.0, 1, "table u only; the autoindex is skipped");
    assert_eq!(listed_names(&conn), vec!["u".to_string()]);
}
