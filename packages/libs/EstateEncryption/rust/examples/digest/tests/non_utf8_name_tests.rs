use super::*;

#[test]
fn non_utf8_index_name_digests_and_its_raw_bytes_are_folded() {
    let build = |name_sql: &str| {
        let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .expect("open in-memory database");
        conn.execute_batch(
            "CREATE TABLE t(v); INSERT INTO t VALUES (1); CREATE INDEX ti ON t(v);",
        )
        .expect("build fixture");
        conn.execute_batch(&format!(
            "PRAGMA writable_schema=ON; \
             UPDATE sqlite_master SET name={name_sql} WHERE name='ti'; \
             PRAGMA writable_schema=OFF;"
        ))
        .expect("rename index");
        conn
    };
    let ff = estate_digest(&build("CAST(x'ff' AS TEXT)")).expect("0xff index name must digest");
    let fe = estate_digest(&build("CAST(x'fe' AS TEXT)")).expect("0xfe index name must digest");
    assert_eq!(ff.schema.0, 2, "table t and the index");
    assert_ne!(ff.schema.1, fe.schema.1, "the raw name bytes are folded");
}

#[test]
fn non_utf8_reserved_name_fails_with_an_error_not_a_decode_failure() {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE t(v); CREATE INDEX ti ON t(v); \
         PRAGMA writable_schema=ON; \
         UPDATE sqlite_master SET name=CAST(x'73716c6974655fff' AS TEXT) WHERE name='ti'; \
         PRAGMA writable_schema=OFF;",
    )
    .expect("build fixture");
    let message = estate_digest(&conn)
        .expect_err("sqlite_<0xff> is reserved and not internal")
        .to_string();
    assert!(
        message.contains("reserved"),
        "the error must be the reserved-object error: {message}"
    );
}

#[test]
fn non_utf8_table_name_fails_with_an_error_that_names_it() {
    // A table name the table list cannot hand to a prepared statement (rusqlite
    // takes SQL as &str): the digest fails closed, naming the table.
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE t(v); INSERT INTO t VALUES (1); \
         PRAGMA writable_schema=ON; \
         UPDATE sqlite_master SET name=CAST(x'61ff62' AS TEXT) WHERE name='t'; \
         PRAGMA writable_schema=OFF;",
    )
    .expect("build fixture");
    let message = estate_digest(&conn)
        .expect_err("a table name that is not UTF-8 cannot be read")
        .to_string();
    assert!(message.contains("not valid UTF-8"), "{message}");
    assert!(message.contains("a\u{FFFD}b"), "the lossy name must print escaped: {message}");
}
