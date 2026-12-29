use super::*;

// ---- reserved-name and writable_schema forgery fixtures ----

/// A database file in the temp directory, removed on drop. Reserved-name
/// fixtures are files because the claim they test is about a file SQLite
/// loads: they are built, closed and reopened before the digest reads them.
pub(super) struct TempDb {
    pub(super) path: PathBuf,
}

impl TempDb {
    pub(super) fn new(tag: &str) -> Self {
        let path = std::env::temp_dir()
            .join(format!("digest_r76_{tag}_{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&path);
        TempDb { path }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(self.path.with_extension("sqlite-journal"));
    }
}

/// Builds a file with `setup`, rewrites sqlite_master with `forge` under
/// `PRAGMA writable_schema`, closes it and reopens it. The tuple drops the
/// connection before the file guard removes the file.
pub(super) fn forged_file(tag: &str, setup: &str, forge: &str) -> (Connection, TempDb) {
    let db = TempDb::new(tag);
    {
        let conn = estate_encryption::sqlite_open_v2(&db.path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .expect("create file");
        conn.execute_batch(setup).expect("build file");
        conn.execute_batch(&format!(
            "PRAGMA writable_schema=ON; {forge} PRAGMA writable_schema=OFF;"
        ))
        .expect("forge sqlite_master");
    }
    (
        estate_encryption::sqlite_open_v2(&db.path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .expect("reopen file"),
        db,
    )
}

/// An in-memory database with table `s(tbl, idx, stat)` whose sqlite_master
/// row is rewritten to the given type, name and sql (None is NULL). The
/// digest reads sqlite_master rows, so the forged row is what it sees. A
/// table row gets `tbl_name` equal to its name, as SQLite writes it; any
/// other type keeps `s`, the table it would belong to.
pub(super) fn forged_row_db(kind: &str, name: &str, sql: Option<&str>) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch("CREATE TABLE s(tbl, idx, stat);")
        .expect("create s");
    let sql = sql.map_or("NULL".to_string(), |s| format!("'{s}'"));
    let tbl_name = if kind == "table" { format!("tbl_name='{name}', ") } else { String::new() };
    conn.execute_batch(&format!(
        "PRAGMA writable_schema=ON; \
         UPDATE sqlite_master SET type='{kind}', name='{name}', {tbl_name}sql={sql} WHERE name='s'; \
         PRAGMA writable_schema=OFF;"
    ))
    .expect("forge sqlite_master row");
    conn
}

// ---- an allow-listed name with a non-canonical sql or tbl_name fails the digest ----

/// Asserts that two files differing only in the content of one column of a
/// forged internal table make the digest fail with an error naming `name`,
/// rather than digest to the same TOTAL. Each file holds table `h(columns)`
/// with one row whose `secret_column` holds the secret, and `h` is renamed to
/// `name` in `sqlite_master` with the sql `CREATE TABLE name(columns)`, so
/// SQLite loads it as the internal table with extra or foreign columns.
pub(super) fn assert_forged_internal_table_fails(tag: &str, name: &str, columns: &str, secret_column: &str) {
    for secret in [111, 999] {
        let (conn, _db) = forged_file(
            &format!("{tag}{secret}"),
            &format!(
                "CREATE TABLE a(x); INSERT INTO a VALUES (1); \
                 CREATE TABLE h({columns}); INSERT INTO h({secret_column}) VALUES ({secret});"
            ),
            &format!(
                "UPDATE sqlite_master SET name='{name}', tbl_name='{name}', \
                 sql='CREATE TABLE {name}({columns})' WHERE name='h';"
            ),
        );
        let loaded: i64 = conn
            .query_row(&format!("SELECT {secret_column} FROM {name};"), [], |r| r.get(0))
            .expect("SQLite must load the forged table");
        assert_eq!(loaded, secret, "fixture precondition: the forged table is readable");
        let err = estate_digest(&conn)
            .expect_err("an allow-listed name with a foreign definition must fail the digest");
        assert!(err.to_string().contains(name), "the error must name the object: {err}");
    }
}
