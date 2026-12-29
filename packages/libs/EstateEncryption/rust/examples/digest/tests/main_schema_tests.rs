use super::*;

#[test]
fn table_digest_reads_the_main_table_not_a_temp_table_of_the_same_name() {
    let main_only = one_row_db("CREATE TABLE t(v);");
    let shadowed = one_row_db("CREATE TABLE t(v);");
    shadowed
        .execute_batch("CREATE TEMP TABLE t(v); INSERT INTO temp.t VALUES ('temp row'), ('another');")
        .expect("create the temp shadow");
    assert_eq!(
        table_digest(&shadowed, "t").expect("shadowed digest"),
        table_digest(&main_only, "t").expect("main digest"),
        "the digest reads only the main schema"
    );
}

/// The primary-key index is looked up in `main`: a temp WITHOUT ROWID table of
/// the same name whose UNIQUE column comes first numbers its autoindexes
/// differently, so an unpinned `pragma_index_list` would name the temp key
/// index and read the wrong key columns, or none.
#[test]
fn primary_key_order_reads_the_main_index_not_a_temp_tables() {
    let build = || {
        let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .expect("open in-memory database");
        conn.execute_batch(
            "CREATE TABLE w(k, v, PRIMARY KEY(k)) WITHOUT ROWID; \
             INSERT INTO w VALUES (2, 'b'), (1, 'a'), (3, 'c');",
        )
        .expect("build main w");
        conn
    };
    let main_only = build();
    let shadowed = build();
    shadowed
        .execute_batch(
            "CREATE TEMP TABLE w(u UNIQUE, k, v, PRIMARY KEY(k)) WITHOUT ROWID; \
             INSERT INTO temp.w VALUES ('z', 9, 'q');",
        )
        .expect("create the temp shadow");
    assert_eq!(
        table_digest(&shadowed, "w").expect("shadowed digest"),
        table_digest(&main_only, "w").expect("main digest"),
        "the key order comes from main's primary-key index"
    );
}

#[test]
fn rowid_alias_reads_the_main_table_columns_not_a_temp_tables() {
    let conn = one_row_db("CREATE TABLE t(v);");
    conn.execute_batch("CREATE TEMP TABLE t(rowid, _rowid_, oid, v);")
        .expect("create the temp shadow");
    assert_eq!(
        rowid_alias(&conn, "t").expect("main t has none of the alias names as columns"),
        "rowid"
    );
}

#[test]
fn sequence_digest_reads_main_sqlite_sequence_not_a_temp_one() {
    let main_only = autoincrement_db();
    let shadowed = autoincrement_db();
    shadowed
        .execute_batch(
            "CREATE TEMP TABLE tmp(id INTEGER PRIMARY KEY AUTOINCREMENT, v); \
             INSERT INTO temp.tmp(v) VALUES ('p'), ('q'), ('r');",
        )
        .expect("create a temp AUTOINCREMENT table");
    assert_eq!(
        sequence_digest(&shadowed).expect("shadowed sequence digest"),
        sequence_digest(&main_only).expect("main sequence digest"),
        "the sequence digest reads main.sqlite_sequence only"
    );
}
