// Row transport between peers, and the reads the tests make of a peer's rows
// and visible facts.

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use locus_kit::{drawer_store::DrawerStore, kg_fact::KGFact};
use persistence_kit::{StorageRow, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::peer::{manifest, Peer};
use super::shared_fixture::{KIT, SENT_AT};

pub(crate) fn rows(peer: &Peer, table: &str) -> Vec<StorageRow> {
    peer.storage.row_store().query(table, None, &[], None, None).unwrap()
}
pub(crate) fn send(a: &mut Peer, b: &mut Peer, table: &str, sequence: &mut i64) {
    let group = rows(a, table);
    send_rows(a, b, table, group, sequence);
}
pub(crate) fn send_rows(a: &mut Peer, b: &mut Peer, table: &str, group: Vec<StorageRow>, sequence: &mut i64) {
    send_rows_at(a, b, table, group, sequence, SENT_AT);
}
/// Sends records stamped at the fixed `physical_time` passed in: SENT_AT for
/// producer rows, or AHEAD_OF_LOCAL_WRITES to win over a receiver's local write
/// on a clock before 2100. Logical counts from `sequence` keep stamps at the same
/// instant rising in call order within one test.
pub(crate) fn send_rows_at(a: &mut Peer, b: &mut Peer, table: &str, group: Vec<StorageRow>, sequence: &mut i64, physical_time: i64) {
    let primary = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
    let count = group.len();
    assert!(!group.is_empty(), "expected producer rows for {table}");
    for values in group {
        let key = match values.get(primary).unwrap() {
            TypedValue::Uuid(id) => *id,
            TypedValue::Text(id) => Uuid::parse_str(id).expect("sync key must be UUID"),
            other => panic!("unexpected sync key: {other:?}"),
        };
        *sequence += 1;
        a.engine.enqueue(SyncRecord::new(table, SyncEventKind::Insert, key,
            Some(SyncValueMap::from_typed(values.values)), HLC { physical_time,
                logical_count: *sequence as i32, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
    }
    assert_eq!(a.engine.push().unwrap().pushed, count);
    assert_eq!(b.engine.pull().unwrap().pulled, count);
}
pub(crate) fn visible(peer: &Peer, source_id: &str) -> Vec<KGFact> {
    peer.store.all_kg_facts().unwrap().into_iter()
        .filter(|fact| fact.source_drawer_id == source_id && fact.predicate == "birthday_on")
        .collect()
}

pub(crate) fn send_all(a: &mut Peer, b: &mut Peer, sequence: &mut i64) {
    for table in ["nodes", "drawers", "derivation_results", "derivation_result_parts", "kg_facts",
        "fact_derivation_bindings", "kg_fact_canonical_values"] {
        send(a, b, table, sequence);
    }
}
