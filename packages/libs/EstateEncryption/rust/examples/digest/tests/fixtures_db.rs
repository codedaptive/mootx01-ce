use super::*;

/// Two tables, `alpha` (three rows) and `beta` (four rows), with every
/// column declared with no type. `alpha` holds an INTEGER, a TEXT and a
/// NULL; a REAL, a BLOB and a TEXT containing the unit separator 0x1f; and
/// an INTEGER, an empty TEXT and an empty BLOB. `beta` holds REAL 1.0,
/// INTEGER 1, TEXT '1' and BLOB x'31', in that order.
pub(super) fn two_table_db() -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch("CREATE TABLE alpha(a, b, c); CREATE TABLE beta(v);")
        .expect("create tables");
    let alpha = [
        [Value::Integer(1), Value::Text("x".into()), Value::Null],
        [
            Value::Real(2.5),
            Value::Blob(vec![0x00, 0x01]),
            Value::Text("a\u{1f}b".into()),
        ],
        [
            Value::Integer(-7),
            Value::Text(String::new()),
            Value::Blob(Vec::new()),
        ],
    ];
    for row in &alpha {
        conn.execute(
            "INSERT INTO alpha(a, b, c) VALUES (?1, ?2, ?3);",
            params_from_iter(row.iter()),
        )
        .expect("insert alpha row");
    }
    let beta = [
        Value::Real(1.0),
        Value::Integer(1),
        Value::Text("1".into()),
        Value::Blob(vec![0x31]),
    ];
    for v in &beta {
        conn.execute("INSERT INTO beta(v) VALUES (?1);", params![v])
            .expect("insert beta row");
    }
    conn
}

/// `CREATE TABLE a(id INTEGER PRIMARY KEY AUTOINCREMENT, v);` with two rows,
/// v = 'x' then v = 'y'. SQLite creates sqlite_sequence with a = 2.
pub(super) fn autoincrement_db() -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE a(id INTEGER PRIMARY KEY AUTOINCREMENT, v); \
         INSERT INTO a(v) VALUES ('x'); \
         INSERT INTO a(v) VALUES ('y');",
    )
    .expect("build autoincrement fixture");
    conn
}

/// `CREATE TABLE w(k PRIMARY KEY, v) WITHOUT ROWID;` with rows (2,'b') then
/// (1,'a'), and a DESC index on v. A scan of the index returns key 2 before
/// key 1, so the digest must sort by primary key to match the literal.
pub(super) fn without_rowid_db() -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE w(k PRIMARY KEY, v) WITHOUT ROWID; \
         INSERT INTO w(k, v) VALUES (2, 'b'); \
         INSERT INTO w(k, v) VALUES (1, 'a'); \
         CREATE INDEX wv ON w(v DESC);",
    )
    .expect("build without-rowid fixture");
    conn
}

/// `t(v)` with two rows at rowids 1 and `second_rowid`. Values and order are
/// the same for every `second_rowid`; only the real rowid differs.
pub(super) fn rowid_db(second_rowid: i64) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute("CREATE TABLE t(v);", []).expect("create t");
    conn.execute("INSERT INTO t(rowid, v) VALUES (1, 'x');", [])
        .expect("insert first row");
    conn.execute("INSERT INTO t(rowid, v) VALUES (?1, 'y');", params![second_rowid])
        .expect("insert second row");
    conn
}

/// Runs `create_t` (which must create table `t`) and inserts one row, 'x',
/// without a column list, so the same insert works for any one-column `t`.
pub(super) fn one_row_db(create_t: &str) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute(create_t, []).expect("create table t");
    conn.execute("INSERT INTO t VALUES ('x');", [])
        .expect("insert one row");
    conn
}
