use crate::scratch::ScratchDir;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::pg_test_support::pg_base_url;
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

const NOW: i64 = 4_000_000_000_000;
const NODE: i32 = 73;

fn store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(1_000, Some(HLCGenerator::new(NODE))).unwrap()
}

fn write_stamp(store: &dyn DrawerStore) -> HLC {
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "audited note", Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let events = store.audit_events_for_row(&id).unwrap();
    assert_eq!(events.len(), 1, "capture has one genesis event");
    events[0].hlc
}

#[test]
fn sqlite_store_draws_from_its_generator() {
    let scratch = ScratchDir::new("draw-audit-stamp");
    let store = SqliteDrawerStore::from_path(
        &scratch.file("estate.db"), 1_000, Some(HLCGenerator::new(NODE)), 5.0,
    ).unwrap();
    let written = write_stamp(&store);
    let first = store.draw_audit_stamp(NOW).unwrap();
    let second = store.draw_audit_stamp(NOW).unwrap();
    assert_eq!(written, HLC::new(NOW, 0, NODE));
    assert_eq!(first, HLC::new(NOW, 1, NODE));
    assert_eq!(second, HLC::new(NOW, 2, NODE));
}

#[test]
fn sqlite_draw_differs_from_separate_same_node_generator() {
    let scratch = ScratchDir::new("draw-audit-stamp-separate-generator");
    let store = SqliteDrawerStore::from_path(
        &scratch.file("estate.db"), 1_000, Some(HLCGenerator::new(NODE)), 5.0,
    ).unwrap();
    assert_eq!(write_stamp(&store), HLC::new(NOW, 0, NODE));
    let mut second = HLCGenerator::new(NODE);
    let separate_stamp = second.send(NOW).unwrap();
    let drawn = store.draw_audit_stamp(NOW).unwrap();
    assert_eq!(separate_stamp, HLC::new(NOW, 0, NODE));
    assert_eq!(drawn, HLC::new(NOW, 1, NODE));
    assert_ne!(drawn, separate_stamp);
}

#[test]
fn postgres_store_draws_after_its_own_write() {
    let Some(url) = pg_base_url("postgres_store_draws_after_its_own_write") else {
        eprintln!("SKIPPED: Postgres draw was not proven");
        return;
    };
    let store = PostgresDrawerStore::from_connection_string(
        &url, NOW, Some(HLCGenerator::new(NODE)),
    ).unwrap();
    let written = write_stamp(&store);
    let first = store.draw_audit_stamp(NOW).unwrap();
    let second = store.draw_audit_stamp(NOW).unwrap();
    assert_eq!(written, HLC::new(NOW, 0, NODE));
    assert_eq!(first, HLC::new(NOW, 1, NODE));
    assert_eq!(second, HLC::new(NOW, 2, NODE));
}

#[test]
fn draws_follow_store_write_at_same_millisecond() {
    let store = store();
    let written = write_stamp(&store);
    let a = store.draw_audit_stamp(NOW).unwrap();
    let b = store.draw_audit_stamp(NOW).unwrap();
    assert!(written < a && written < b);
    assert_eq!(written, HLC::new(NOW, 0, NODE));
    assert_eq!(a, HLC::new(NOW, 1, NODE));
    assert_eq!(b, HLC::new(NOW, 2, NODE));
}

#[test]
fn store_write_follows_draws_at_same_millisecond() {
    let store = store();
    let a = store.draw_audit_stamp(NOW).unwrap();
    let b = store.draw_audit_stamp(NOW).unwrap();
    let written = write_stamp(&store);
    assert!(a < b && b < written);
    assert_eq!(written, HLC::new(NOW, 2, NODE));
}

#[test]
fn drawn_stamp_uses_store_node_id() {
    let store = store();
    let written = write_stamp(&store);
    let drawn = store.draw_audit_stamp(NOW).unwrap();
    assert_eq!(written.node_id, NODE);
    assert_eq!(drawn.node_id, written.node_id);
}
