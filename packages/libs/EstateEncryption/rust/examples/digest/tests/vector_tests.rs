use super::*;

#[test]
fn estate_digest_two_tables_per_table_rows_and_digests() {
    let conn = two_table_db();
    let digest = estate_digest(&conn).expect("estate digest");
    let got: Vec<(String, u64, String)> = digest
        .tables
        .iter()
        .map(|(name, rows, d)| (name.clone(), *rows, hex16(*d)))
        .collect();
    assert_eq!(
        got,
        vec![
            ("alpha".to_string(), 3, "abc66b13c9235944".to_string()),
            ("beta".to_string(), 4, "64f871fc86cf6527".to_string()),
        ]
    );
}

#[test]
fn estate_digest_two_tables_total_matches_vector() {
    let conn = two_table_db();
    let digest = estate_digest(&conn).expect("estate digest");
    assert_eq!(
        hex16(digest.total),
        "2274fb6fd1f81c15",
        "TOTAL over alpha and beta"
    );
}

#[test]
fn two_table_schema_digest_matches_vector() {
    let conn = two_table_db();
    let (objects, digest) = schema_digest(&conn).expect("schema digest");
    assert_eq!(objects, 2, "tables alpha and beta");
    assert_eq!(hex16(digest), "323b08d95458a9c2", "SCHEMA over alpha and beta");
}

#[test]
fn two_table_sequence_digest_is_the_absent_vector() {
    let conn = two_table_db();
    let (entries, digest) = sequence_digest(&conn).expect("sequence digest");
    assert_eq!(entries, None, "no sqlite_sequence table");
    assert_eq!(hex16(digest), "af63bd4c8601b7df", "SEQUENCE absent");
}

#[test]
fn autoincrement_table_digest_matches_vector() {
    let conn = autoincrement_db();
    let (rows, digest) = table_digest(&conn, "a").expect("table digest");
    assert_eq!(rows, 2);
    assert_eq!(hex16(digest), "01ee8b47eb6b7d0a", "table a, rowids 1 and 2");
}

#[test]
fn autoincrement_schema_digest_matches_vector() {
    let conn = autoincrement_db();
    let (objects, digest) = schema_digest(&conn).expect("schema digest");
    assert_eq!(objects, 1, "table a; sqlite_sequence is reserved and not counted");
    assert_eq!(hex16(digest), "e9097a54baa95547", "SCHEMA with AUTOINCREMENT");
}

#[test]
fn autoincrement_sequence_digest_matches_vector() {
    let conn = autoincrement_db();
    let (entries, digest) = sequence_digest(&conn).expect("sequence digest");
    assert_eq!(entries, Some(1), "one sqlite_sequence row, for a");
    assert_eq!(hex16(digest), "72a4b25da4fcd026", "SEQUENCE with a = 2");
}

#[test]
fn autoincrement_total_matches_vector() {
    let conn = autoincrement_db();
    let digest = estate_digest(&conn).expect("estate digest");
    assert_eq!(
        hex16(digest.total),
        "cc7a05f3cf5d3b43",
        "TOTAL over table a, SCHEMA and SEQUENCE"
    );
}

#[test]
fn without_rowid_table_digest_folds_rows_in_key_order_with_no_rowid() {
    let conn = without_rowid_db();
    let (rows, digest) = table_digest(&conn, "w").expect("table digest");
    assert_eq!(rows, 2);
    assert_eq!(hex16(digest), "6266df3f1aaf197f", "table w, keys 1 then 2");
}
