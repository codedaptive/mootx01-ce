// codechi:test zit

use crate::common;
use common::TestDatabase;
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use super::support_ial::*;


#[test]
fn postgres_index_on_a_column_the_ladder_adds_is_created_after_the_ladder() {
    let Some(db) = TestDatabase::from_env("postgres_index_on_a_column_the_ladder_adds_is_created_after_the_ladder")
    else {
        return;
    };
    ial_reset(&db);

    let a = open_at(&db, &ial_v1());
    a.row_store().insert(IAL_TABLE, ial_row("c1", "p")).expect("insert under v1");
    a.close().expect("close v1");

    let b = open_at(&db, &ial_v1());
    crate::admitted::pg(&b, &ial_v2()).unwrap();
    let rows = b.row_store().query(IAL_TABLE, None, &[], None, None).expect("read through v2");
    assert_eq!(rows.len(), 1, "the row written under v1 must survive the hop");
    assert_eq!(rows[0].values.get("content_id"), Some(&TypedValue::Text("c1".to_string())));
    assert_eq!(rows[0].values.get("operational_bitmap"), Some(&TypedValue::Bitmap(0)));
    b.close().expect("close v2");

    let mut client = postgres::Client::connect(&db, postgres::NoTls).expect("raw client");
    assert_eq!(ial_column_count(&mut client), 1, "the 1->2 hop must add operational_bitmap");
    let defs = ial_index_defs(&mut client);
    assert_eq!(defs.len(), 1, "the declared index must exist after open v2: {defs:?}");
    assert!(defs[0].contains("operational_bitmap"), "index definition: {}", defs[0]);

    let c = open_at(&db, &ial_v2());
    c.close().expect("close reopened v2");
    assert_eq!(ial_index_defs(&mut client).len(), 1, "the index must survive a reopen at v2");
}
