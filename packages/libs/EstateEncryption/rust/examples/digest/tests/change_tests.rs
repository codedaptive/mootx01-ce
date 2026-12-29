use super::*;

#[test]
fn changed_rowid_changes_table_digest_and_total() {
    let low = rowid_db(2);
    let high = rowid_db(3);
    let a = table_digest(&low, "t").expect("table digest");
    let b = table_digest(&high, "t").expect("table digest");
    assert_ne!(
        a, b,
        "rowids 1,2 and 1,3 hold the same values in the same order"
    );
    assert_ne!(
        estate_digest(&low).expect("estate digest").total,
        estate_digest(&high).expect("estate digest").total,
        "TOTAL must change with a rowid"
    );
}

#[test]
fn changed_create_sql_changes_schema_and_total_not_table_digest() {
    let by_v = one_row_db("CREATE TABLE t(v);");
    let by_w = one_row_db("CREATE TABLE t(w);");
    assert_eq!(
        table_digest(&by_v, "t").expect("table digest"),
        table_digest(&by_w, "t").expect("table digest"),
        "the table digest folds values, not column names"
    );
    assert_ne!(
        schema_digest(&by_v).expect("schema digest"),
        schema_digest(&by_w).expect("schema digest"),
        "SCHEMA must change with the CREATE sql"
    );
    assert_ne!(
        estate_digest(&by_v).expect("estate digest").total,
        estate_digest(&by_w).expect("estate digest").total,
        "TOTAL must change with the CREATE sql"
    );
}

#[test]
fn changed_sqlite_sequence_changes_sequence_and_total_not_table_digest() {
    let plain = autoincrement_db();
    let bumped = autoincrement_db();
    bumped
        .execute("UPDATE sqlite_sequence SET seq=100;", [])
        .expect("bump sqlite_sequence");
    assert_eq!(
        table_digest(&plain, "a").expect("table digest"),
        table_digest(&bumped, "a").expect("table digest"),
        "table a holds the same rows"
    );
    assert_ne!(
        sequence_digest(&plain).expect("sequence digest"),
        sequence_digest(&bumped).expect("sequence digest"),
        "SEQUENCE must change with sqlite_sequence"
    );
    assert_ne!(
        estate_digest(&plain).expect("estate digest").total,
        estate_digest(&bumped).expect("estate digest").total,
        "TOTAL must change with sqlite_sequence"
    );
}

#[test]
fn added_index_changes_schema_and_total_not_table_digest() {
    let plain = one_row_db("CREATE TABLE t(v);");
    let indexed = one_row_db("CREATE TABLE t(v);");
    indexed
        .execute("CREATE INDEX ti ON t(v);", [])
        .expect("create index");
    assert_eq!(
        table_digest(&plain, "t").expect("table digest"),
        table_digest(&indexed, "t").expect("table digest"),
        "the index does not change table t's rows"
    );
    assert_ne!(
        schema_digest(&plain).expect("schema digest"),
        schema_digest(&indexed).expect("schema digest"),
        "SCHEMA must change with an added index"
    );
    assert_ne!(
        estate_digest(&plain).expect("estate digest").total,
        estate_digest(&indexed).expect("estate digest").total,
        "TOTAL must change with an added index"
    );
}

#[test]
fn identical_copies_built_twice_have_equal_digests() {
    let first = estate_digest(&mixed_db()).expect("estate digest");
    let second = estate_digest(&mixed_db()).expect("estate digest");
    assert_eq!(
        first, second,
        "every digest of two identically built copies must match"
    );
}
