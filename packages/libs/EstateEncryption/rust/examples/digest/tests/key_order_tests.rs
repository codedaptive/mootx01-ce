use super::*;

#[test]
fn without_rowid_orders_by_the_primary_key_collation_not_the_column_collation() {
    let plain = collated_pk_db(false);
    let indexed = collated_pk_db(true);
    let (rows_a, a) = table_digest(&plain, "w").expect("table digest");
    let (rows_b, b) = table_digest(&indexed, "w").expect("table digest");
    assert_eq!((rows_a, rows_b), (2, 2));
    assert_eq!(hex16(a), "565fc26defc0bed7", "keys 'A' then 'a' (BINARY)");
    assert_eq!(
        hex16(b),
        "565fc26defc0bed7",
        "an index on (k, v DESC) must not change the order"
    );
}

#[test]
fn without_rowid_descending_primary_key_folds_rows_in_descending_key_order() {
    let conn = descending_pk_db();
    let (rows, digest) = table_digest(&conn, "d").expect("table digest");
    assert_eq!(rows, 3);
    assert_eq!(hex16(digest), "0c2369069260cb62", "keys 3, 2, 1");
}
