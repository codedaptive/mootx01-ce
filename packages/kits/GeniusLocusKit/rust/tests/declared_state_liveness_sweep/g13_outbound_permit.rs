// codechi:test rit
// MARK: - G13: derivation sync outbound permit (drawers table)

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use convergence_kit::outbound_authorization::OutboundSyncAuthorizing;
use genius_locus_kit::derivation_sync_storage::DerivationSyncStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::Storage;
use persistence_kit::TypedValue;
use uuid::Uuid;

use super::support::{assert_live_set, provisioned, raws, seed, set_drawer_bitmaps};

/// G13: the outbound authorizer permits a drawer row iff its raw is in the
/// declared set D = {0,1,2,3,16,17,18,19}. Tier and tombstone rules unchanged
/// (tier 0, tombstone null here).
#[test]
fn g13_outbound_drawer_permit_set_is_declared_states_d() {
    let schema = SchemaDeclaration::new(
        "declared-state-liveness-sweep-drawers",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::bitmap("adjectiveBitmap"),
                ColumnDeclaration::text("tombstonedAt").nullable(),
            ],
            vec!["id".to_string()],
        )],
    );
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    base.open(&schema).expect("open drawers schema");
    let sync = DerivationSyncStorage::with_source_access(base.clone(), Arc::new(|_, _| Ok(true)));
    let mut permitted = BTreeSet::new();
    for r in raws() {
        let id = format!("sync-drawer-{r}");
        let values = BTreeMap::from([
            ("id".to_string(), TypedValue::Text(id.clone())),
            ("adjectiveBitmap".to_string(), TypedValue::Bitmap(r)),
            ("tombstonedAt".to_string(), TypedValue::Null),
        ]);
        base.row_store().insert("drawers", values.clone()).expect("insert drawer row");
        if sync.permits_outbound("drawers", &values).expect("permits_outbound") {
            permitted.insert(r);
        }
    }
    assert_live_set("G13 outbound drawer permit", &permitted, &BTreeSet::from([0, 1, 2, 3, 16, 17, 18, 19]));
}

#[test]
fn g13_outbound_fact_permit_follows_source_declared_states_d() {
    let (coord, handle, storage) = provisioned("g13-fact");
    let sync = DerivationSyncStorage::with_source_access(storage.clone(), Arc::new(|_, _| Ok(true)));
    let source = seed(&coord, &handle, &storage, "outbound source", 0, 0);
    let mut permitted = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &source, r, 0);
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Text(format!("fact-{r}"))),
            ("sourceDrawerID".into(), TypedValue::Text(source.clone())),
            ("adjectiveBitmap".into(), TypedValue::Bitmap(0)),
            ("tombstonedAt".into(), TypedValue::Null),
        ]);
        if sync.permits_outbound("kg_facts", &values)
            .unwrap_or_else(|error| panic!("raw {r}: fact permit failed: {error:?}")) { permitted.insert(r); }
    }
    assert_live_set("G13 outbound fact source", &permitted, &BTreeSet::from([0,1,2,3,16,17,18,19]));
}
