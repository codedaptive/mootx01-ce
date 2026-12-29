//! Shared setup for the `inbound_sync_tests` tests.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use uuid::Uuid;

use crate::scratch::ScratchDir;

/// `base` and `seam` hold the SQLite connection. `_scratch` is declared last, so
/// they drop before the directory is deleted.
pub(super) struct Minimal { pub(super) base: Arc<dyn Storage>, pub(super) seam: InboundSyncStorage, pub(super) _scratch: ScratchDir }
pub(super) fn minimal() -> Minimal {
    let scratch = ScratchDir::new("inbound-bits");
    let path = scratch.file("locus_inbound_bits.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 });
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
    base.open(&SchemaDeclaration::new("InboundBitsTest", 1, vec![
        TableDeclaration::new("drawers",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("content"), ColumnDeclaration::bitmap("operationalBitmap")],
            vec!["id".to_string()]),
        TableDeclaration::new("kg_facts",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::bitmap("operationalBitmap")],
            vec!["id".to_string()]),
    ])).expect("schema");
    Minimal { seam: InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock()), base, _scratch: scratch }
}
pub(super) fn row(content: Option<&str>, bits: Option<TypedValue>) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::from([("id".to_string(), TypedValue::Text("d1".into()))]);
    if let Some(content) = content { values.insert("content".into(), TypedValue::Text(content.into())); }
    if let Some(bits) = bits { values.insert("operationalBitmap".into(), bits); }
    values
}
pub(super) fn stored(m: &Minimal, table: &str) -> Option<i64> {
    let rows = m.base.row_store().query(table, None, &[], None, None).unwrap();
    rows.first().map(|r| match r.get("operationalBitmap") {
        Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, other => panic!("stored {other:?}") })
}
