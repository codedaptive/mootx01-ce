use super::*;

/// `r(rowid, v)`: the first column shadows the rowid name, so the real rowid is
/// reached through `_rowid_`. With `pad` false the surviving row has rowid 1.
/// With `pad` true a row is inserted first and deleted afterwards, so the
/// surviving row has rowid 2. Column values are identical in both copies.
pub(super) fn shadowed_rowid_db(pad: bool) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute("CREATE TABLE r(rowid, v);", [])
        .expect("create r");
    if pad {
        conn.execute("INSERT INTO r(v) VALUES ('pad');", [])
            .expect("insert pad row");
    }
    conn.execute("INSERT INTO r(v) VALUES ('x');", [])
        .expect("insert x row");
    if pad {
        conn.execute("DELETE FROM r WHERE v = 'pad';", [])
            .expect("delete pad row");
    }
    conn
}

/// `<name>(x)` with one INTEGER row holding `value`.
pub(super) fn named_table_db(name: &str, value: i64) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute(&format!("CREATE TABLE {name}(x);"), [])
        .expect("create named table");
    conn.execute(&format!("INSERT INTO {name}(x) VALUES (?1);"), params![value])
        .expect("insert named row");
    conn
}

/// A database holding every kind of object the digest folds: a rowid table,
/// an AUTOINCREMENT table (so sqlite_sequence exists), a WITHOUT ROWID table,
/// an index, and a user table whose name starts with `sqlite` but not `sqlite_`.
pub(super) fn mixed_db() -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE t(v); \
         INSERT INTO t(v) VALUES (1.0); \
         INSERT INTO t(v) VALUES ('1'); \
         CREATE TABLE a(id INTEGER PRIMARY KEY AUTOINCREMENT, v); \
         INSERT INTO a(v) VALUES ('x'); \
         INSERT INTO a(v) VALUES ('y'); \
         CREATE TABLE w(k PRIMARY KEY, v) WITHOUT ROWID; \
         INSERT INTO w(k, v) VALUES (2, 'b'); \
         INSERT INTO w(k, v) VALUES (1, 'a'); \
         CREATE INDEX wv ON w(v DESC); \
         CREATE TABLE sqlite1(x); \
         INSERT INTO sqlite1(x) VALUES (9);",
    )
    .expect("build mixed fixture");
    conn
}

/// The table names in the order `estate_digest` lists them.
pub(super) fn listed_names(conn: &Connection) -> Vec<String> {
    estate_digest(conn)
        .expect("estate digest")
        .tables
        .into_iter()
        .map(|(name, _, _)| name)
        .collect()
}

/// `w(k COLLATE NOCASE, v, PRIMARY KEY(k COLLATE BINARY)) WITHOUT ROWID` with
/// rows ('a','z') then ('A','b'). The column collates NOCASE and the key
/// BINARY, so 'a' and 'A' are distinct keys that tie under the column's
/// collation. With `with_index`, the index (k, v DESC) is added; scanning it
/// returns 'a' (v 'z') before 'A' (v 'b').
pub(super) fn collated_pk_db(with_index: bool) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE w(k COLLATE NOCASE, v, PRIMARY KEY(k COLLATE BINARY)) WITHOUT ROWID; \
         INSERT INTO w(k, v) VALUES ('a', 'z'); \
         INSERT INTO w(k, v) VALUES ('A', 'b');",
    )
    .expect("build collated pk fixture");
    if with_index {
        conn.execute("CREATE INDEX wk ON w(k, v DESC);", [])
            .expect("create index");
    }
    conn
}

/// `d(k, v, PRIMARY KEY(k DESC)) WITHOUT ROWID` with keys inserted 1, 3, 2.
pub(super) fn descending_pk_db() -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE d(k, v, PRIMARY KEY(k DESC)) WITHOUT ROWID; \
         INSERT INTO d(k, v) VALUES (1, 'a'); \
         INSERT INTO d(k, v) VALUES (3, 'c'); \
         INSERT INTO d(k, v) VALUES (2, 'b');",
    )
    .expect("build descending pk fixture");
    conn
}
