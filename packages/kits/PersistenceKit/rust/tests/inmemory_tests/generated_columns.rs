// codechi:test zit
//! Generated columns: materialized on insert, recomputed on update, filterable, rendered as SQL.

use super::*;

// ----- Generated columns -----

#[test]
fn generated_columns_materialize_on_insert() {
    let storage = generated_storage();
    let rs = storage.row_store();
    let id = Uuid::new_v4();
    let mut v = BTreeMap::new();
    v.insert("id".to_string(), TypedValue::Uuid(id));
    v.insert("flags".to_string(), TypedValue::Bitmap(0xA5));
    v.insert("name".to_string(), TypedValue::Text("a".into()));
    rs.insert("gen_items", v).unwrap();

    let rows = rs
        .query(
            "gen_items",
            Some(&StoragePredicate::Eq(
                Column::new("gen_items", "id"),
                TypedValue::Uuid(id),
            )),
            &[],
            None,
            None,
        )
        .unwrap();
    assert_eq!(rows.len(), 1);
    // 0xA5 = 1010_0101: low=0x5, high=0xA, bit7 set.
    assert_eq!(rows[0].get("low_nibble"), Some(&TypedValue::Int(0x5)));
    assert_eq!(rows[0].get("high_nibble"), Some(&TypedValue::Int(0xA)));
    assert_eq!(rows[0].get("has_bit7"), Some(&TypedValue::Bool(true)));
}

#[test]
fn generated_columns_recompute_on_update() {
    let storage = generated_storage();
    let rs = storage.row_store();
    let id = Uuid::new_v4();
    let mut v = BTreeMap::new();
    v.insert("id".to_string(), TypedValue::Uuid(id));
    v.insert("flags".to_string(), TypedValue::Bitmap(0x42));
    v.insert("name".to_string(), TypedValue::Text("b".into()));
    rs.insert("gen_items", v).unwrap();

    // 0x42: low=0x2, bit7 clear.
    let rows = rs
        .query(
            "gen_items",
            Some(&StoragePredicate::Eq(
                Column::new("gen_items", "id"),
                TypedValue::Uuid(id),
            )),
            &[],
            None,
            None,
        )
        .unwrap();
    assert_eq!(rows[0].get("low_nibble"), Some(&TypedValue::Int(0x2)));
    assert_eq!(rows[0].get("has_bit7"), Some(&TypedValue::Bool(false)));

    // Update source column; generated value recomputes.
    let mut upd = BTreeMap::new();
    upd.insert("flags".to_string(), TypedValue::Bitmap(0x0F));
    rs.update(
        "gen_items",
        upd,
        &StoragePredicate::Eq(Column::new("gen_items", "id"), TypedValue::Uuid(id)),
    )
    .unwrap();
    let rows2 = rs
        .query(
            "gen_items",
            Some(&StoragePredicate::Eq(
                Column::new("gen_items", "id"),
                TypedValue::Uuid(id),
            )),
            &[],
            None,
            None,
        )
        .unwrap();
    assert_eq!(rows2[0].get("low_nibble"), Some(&TypedValue::Int(0xF)));
    assert_eq!(rows2[0].get("has_bit7"), Some(&TypedValue::Bool(false)));
}

#[test]
fn generated_column_is_filterable() {
    let storage = generated_storage();
    let rs = storage.row_store();
    for flags in [0xA5_i64, 0x42, 0x05] {
        let mut v = BTreeMap::new();
        v.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
        v.insert("flags".to_string(), TypedValue::Bitmap(flags));
        v.insert("name".to_string(), TypedValue::Text("x".into()));
        rs.insert("gen_items", v).unwrap();
    }
    // 0xA5 and 0x05 both have low nibble 0x5.
    let count = rs
        .count(
            "gen_items",
            Some(&StoragePredicate::Eq(
                Column::new("gen_items", "low_nibble"),
                TypedValue::Int(0x5),
            )),
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn generated_sql_renders_for_sql_backends() {
    // The rendered DDL is used by the SQLite and PostgreSQL backends;
    // this pins the canonical generated-column DDL format.
    let expr = GeneratedExpression::BitAnd(
        Box::new(GeneratedExpression::ShiftRight(
            Box::new(GeneratedExpression::Column("flags".into())),
            6,
        )),
        Box::new(GeneratedExpression::Literal(0x3F)),
    );
    assert_eq!(expr.render_sql(), "((\"flags\" >> 6) & 63)");
}
