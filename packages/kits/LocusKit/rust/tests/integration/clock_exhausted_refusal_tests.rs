use std::sync::Arc;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::kg_fact::KGFact;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::predicate::{OrderClause, OrderDirection};
use persistence_kit::types::Column;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

const NOW: i64 = 4_000_000_000_000;

#[test]
fn sibling_expunge_rolls_back_on_clock_exhaustion() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let healthy = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    let lineage = Uuid::new_v4();
    let ids = [Uuid::new_v4().to_string(), Uuid::new_v4().to_string()];
    for id in &ids {
        let mut drawer = Drawer::new(id, format!("capture {id}"), Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        drawer.lineage_id = lineage;
        drawer.udc_code = "001".to_string();
        healthy.add_drawer(&drawer, NOW).unwrap();
    }
    let store = InMemoryDrawerStore::with_storage(storage.clone(), NOW,
        Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX - 1))).unwrap();
    let order = [OrderClause::new(Column::new("drawers", "id"), OrderDirection::Ascending)];
    let before = storage.row_store().query("drawers", None, &order, None, None).unwrap();
    assert_eq!(before.len(), 2);
    let audit_count = store.audit_events(None, 100).unwrap().len();

    assert!(matches!(store.expunge_gated(&ids[1], "alice", None, NOW, true,
        AdjectiveSensitivity::Secret, false), Err(LocusKitError::HlcCounterExhausted)));

    let after = storage.row_store().query("drawers", None, &order, None, None).unwrap();
    assert_eq!(after.len(), 2);
    for (before, after) in before.iter().zip(&after) {
        assert_eq!(after.values, before.values);
    }
    assert_eq!(store.audit_events(None, 100).unwrap().len(), audit_count);
}

#[test]
fn regrade_refuses_when_clock_exhausts() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let healthy = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "capture", Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    healthy.add_drawer(&drawer, NOW).unwrap();
    let fact = KGFact::new(Uuid::new_v4().to_string(), "s".into(), "p".into(), "o".into(), id.clone(), NOW);
    healthy.add_kg_fact(&fact).unwrap();
    let store = InMemoryDrawerStore::with_storage(storage.clone(), NOW,
        Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX - 1))).unwrap();
    let drawers = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    let facts = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!((drawers.len(), facts.len()), (1, 1));
    let audit_count = store.audit_events(None, 100).unwrap().len();

    assert!(matches!(store.mutate_adjective(&id, 2048, "alice", None, NOW),
        Err(LocusKitError::HlcCounterExhausted)));

    let after_drawers = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    let after_facts = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!((after_drawers.len(), after_facts.len()), (1, 1));
    assert_eq!(after_drawers[0].values, drawers[0].values);
    assert_eq!(after_facts[0].values, facts[0].values);
    assert_eq!(store.audit_events(None, 100).unwrap().len(), audit_count);
}

#[test]
fn expunge_refuses_exhausted_clock_without_writing() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let healthy = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "audited note", Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    healthy.add_drawer(&drawer, NOW).unwrap();
    let exhausted = InMemoryDrawerStore::with_storage(
        storage.clone(), NOW, Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX)),
    ).unwrap();
    let before = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert_eq!(before.len(), 1);
    let audit_count = exhausted.audit_events(None, 100).unwrap().len();
    assert_eq!(audit_count, 1);

    assert!(matches!(
        exhausted.expunge_gated(&id, "alice", None, NOW, true, AdjectiveSensitivity::Secret, false),
        Err(LocusKitError::HlcCounterExhausted)
    ));

    let after = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].values, before[0].values);
    assert_eq!(exhausted.audit_events(None, 100).unwrap().len(), audit_count);
}

#[test]
fn add_drawer_refuses_exhausted_clock_without_writing() {
    let store = InMemoryDrawerStore::new(NOW, Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX))).unwrap();
    let before = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    let mut drawer = Drawer::new(&Uuid::new_v4().to_string(), "audited note", Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    assert!(matches!(store.add_drawer(&drawer, NOW), Err(LocusKitError::HlcCounterExhausted)));
    let after = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert_eq!(before, after);
    assert_eq!(after, (0, 0, 0, 0));
}

#[test]
fn add_tunnel_audited_refuses_exhausted_clock_without_writing() {
    let store = InMemoryDrawerStore::new(NOW, Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX))).unwrap();
    let before = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    let tunnel = Tunnel::new(Uuid::new_v4().to_string(), "wing".into(), "room".into(), "other".into(), "room".into(), "link".into(), "alice".into(), NOW);
    assert!(matches!(store.add_tunnel_audited(&tunnel, "alice", NOW), Err(LocusKitError::HlcCounterExhausted)));
    let after = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert_eq!(before, after);
    assert_eq!(after, (0, 0, 0, 0));
}

#[test]
fn draw_audit_stamp_refuses_exhausted_clock_without_writing() {
    let store = InMemoryDrawerStore::new(NOW, Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX))).unwrap();
    let before = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert!(matches!(store.draw_audit_stamp(NOW), Err(LocusKitError::HlcCounterExhausted)));
    let after = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert_eq!(before, after);
    assert_eq!(after, (0, 0, 0, 0));
}

#[test]
fn create_root_refuses_exhausted_clock_without_writing() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let nodes = NodeStore::new(store.storage().unwrap(), Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX)));
    let before = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert!(matches!(nodes.create_root("Estate", NOW), Err(LocusKitError::HlcCounterExhausted)));
    let after = (store.all_drawers().unwrap().len(), store.all_tunnels().unwrap().len(), store.storage().unwrap().row_store().query("nodes", None, &[], None, None).unwrap().len(), store.audit_events(None, 100).unwrap().len());
    assert_eq!(before, after);
    assert_eq!(after, (0, 0, 0, 0));
}
