use super::*;

#[test]
fn writable_schema_table_named_sqlite_hidden_makes_the_digest_fail() {
    for secret in [111, 999] {
        let (conn, _db) = forged_file(
            &format!("hidden{secret}"),
            &format!(
                "CREATE TABLE a(x); INSERT INTO a VALUES (1); \
                 CREATE TABLE h(secret); INSERT INTO h VALUES ({secret});"
            ),
            "UPDATE sqlite_master SET name='sqlite_hidden', tbl_name='sqlite_hidden', \
             sql='CREATE TABLE sqlite_hidden(secret)' WHERE name='h';",
        );
        let loaded: i64 = conn
            .query_row("SELECT secret FROM sqlite_hidden;", [], |r| r.get(0))
            .expect("SQLite must load the reserved-name table");
        assert_eq!(loaded, secret, "fixture precondition: the hidden table is readable");
        let err = estate_digest(&conn)
            .expect_err("a reserved-name table that is not internal must fail the digest");
        assert!(
            err.to_string().contains("sqlite_hidden"),
            "the error must name the object: {err}"
        );
    }
}

/// SQLite loads a `sqlite_master` row whose type is `table` in any ASCII case
/// as a table, so a list filtered on `type='table'` would skip its rows. Each
/// spelling, with either payload, must fail the digest naming the object.
#[test]
fn table_row_whose_type_is_not_lowercase_table_makes_the_digest_fail() {
    for kind in ["TABLE", "Table"] {
        for secret in [111, 999] {
            let (conn, _db) = forged_file(
                &format!("kind{kind}{secret}"),
                &format!(
                    "CREATE TABLE a(x); INSERT INTO a VALUES (1); \
                     CREATE TABLE h(secret); INSERT INTO h VALUES ({secret});"
                ),
                &format!("UPDATE sqlite_master SET type='{kind}' WHERE name='h';"),
            );
            let loaded: i64 = conn
                .query_row("SELECT secret FROM h;", [], |r| r.get(0))
                .expect("SQLite must load the table whatever the case of its type");
            assert_eq!(loaded, secret, "fixture precondition: the table is readable");
            let err = estate_digest(&conn)
                .expect_err("a sqlite_master type other than table, index, view or trigger must fail the digest");
            let text = err.to_string();
            assert!(text.contains(kind) && text.contains(" h"), "the error must name the type and object: {text}");
        }
    }
}

/// SQL equality never matches a BLOB against TEXT, so a type or name stored as
/// a BLOB with the bytes `table` or `sqlite_sequence` would pass a byte check
/// and still be missed by the `type='table'` list and the `sqlite_sequence`
/// presence query. Both forgeries, with either payload, must fail the digest
/// naming the object.
#[test]
fn sqlite_master_type_or_name_stored_as_a_blob_makes_the_digest_fail() {
    for secret in [111, 999] {
        let (conn, _db) = forged_file(
            &format!("blobtype{secret}"),
            &format!(
                "CREATE TABLE a(x); INSERT INTO a VALUES (1); \
                 CREATE TABLE h(secret); INSERT INTO h VALUES ({secret});"
            ),
            "UPDATE sqlite_master SET type=x'7461626c65' WHERE name='h';",
        );
        let loaded: i64 = conn
            .query_row("SELECT secret FROM h;", [], |r| r.get(0))
            .expect("SQLite must load the table whose type is a BLOB");
        assert_eq!(loaded, secret, "fixture precondition: the table is readable");
        let err = estate_digest(&conn).expect_err("a BLOB type must fail the digest");
        assert!(err.to_string().contains(" h"), "the error must name the object: {err}");

        let (conn, _db) = forged_file(
            &format!("blobseq{secret}"),
            &format!(
                "CREATE TABLE a(id INTEGER PRIMARY KEY AUTOINCREMENT, v); \
                 INSERT INTO a(id, v) VALUES ({secret}, 1);"
            ),
            "UPDATE sqlite_master SET name=x'73716c6974655f73657175656e6365' WHERE name='sqlite_sequence';",
        );
        let seq: i64 = conn
            .query_row("SELECT seq FROM sqlite_sequence;", [], |r| r.get(0))
            .expect("SQLite must load sqlite_sequence whose name is a BLOB");
        assert_eq!(seq, secret, "fixture precondition: sqlite_sequence is readable");
        let err = estate_digest(&conn).expect_err("a BLOB name must fail the digest");
        assert!(err.to_string().contains("sqlite_sequence"), "the error must name the object: {err}");
    }
}

#[test]
fn writable_schema_trigger_named_sqlite_trg_makes_the_digest_fail() {
    let (conn, _db) = forged_file(
        "trigger",
        "CREATE TABLE a(x); CREATE TABLE log(y); \
         CREATE TRIGGER t AFTER INSERT ON a BEGIN INSERT INTO log VALUES (new.x); END;",
        "UPDATE sqlite_master SET name='sqlite_trg', \
         sql=replace(sql, 'TRIGGER t ', 'TRIGGER sqlite_trg ') WHERE name='t';",
    );
    let err = estate_digest(&conn)
        .expect_err("a reserved-name trigger that is not internal must fail the digest");
    assert!(
        err.to_string().contains("sqlite_trg"),
        "the error must name the object: {err}"
    );
    conn.execute("INSERT INTO a VALUES (7);", [])
        .expect("insert into a");
    let fired: i64 = conn
        .query_row("SELECT count(*) FROM log;", [], |r| r.get(0))
        .expect("count log");
    assert_eq!(fired, 1, "fixture precondition: SQLite loaded the trigger and it fires");
}
