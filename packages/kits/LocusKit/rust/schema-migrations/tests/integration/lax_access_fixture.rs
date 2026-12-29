use std::collections::BTreeMap;
use std::sync::Arc;

pub const NOW: i64 = 1_790_000_000_000;
use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{Column, OrderClause, Storage, StoragePredicate, TypedValue};

pub fn estate() -> (ScratchDir, Arc<SqliteDrawerStore>, Estate, Arc<dyn Storage>) {
    let scratch = ScratchDir::new("lax-access-clock");
    let store = Arc::new(SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).unwrap();
    let storage = store.storage().unwrap();
    (scratch, store, estate, storage)
}

pub fn snapshot(storage: &dyn Storage, table: &str) -> Vec<BTreeMap<String, TypedValue>> {
    storage.row_store().query(table, None, &[OrderClause::ascending(Column::new(table, "id"))], None, None)
        .unwrap().into_iter().map(|row| row.values).collect()
}

pub fn write_bitmap(storage: &dyn Storage, table: &str, id: &str, column: &str, bitmap: i64) {
    storage.row_store().update(table, BTreeMap::from([(column.into(), TypedValue::Bitmap(bitmap))]),
        &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))).unwrap();
}
