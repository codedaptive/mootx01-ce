// codechi:test rit
// A peer's erase of an ever-accepted drawer is refused and counted.

use std::time::{SystemTime, UNIX_EPOCH};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use locus_kit::drawer_store::DrawerStore;
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

/// LOCUSKIT_SPEC § S-3: a peer's expunge (the drawer row
/// sent tombstoned) or tombstone for a drawer this device holds as ever
/// accepted is refused at LocusKit's inbound seam, under the ceiling and the
/// derivation boundary, and the engine counts it as a conflict: nothing
/// applies, the drawer keeps its content, and no tombstone HLC is recorded.
/// Swift twin: none in the GLK Swift tests.
#[test]
fn a_peers_erase_of_an_ever_accepted_drawer_is_refused_and_counted() {
    use locus_kit::frames::MutationKind;
    let (mut a, mut b, source_id, _result_id, _policies) = produced();
    let mut sequence = 0;
    for table in ["nodes", "drawers"] { send(&mut a, &mut b, table, &mut sequence); }
    // This device accepts the drawer, then contests it: bit 31 and the audit trail.
    b.coordinator.mutate_at(&b.handle, &source_id, MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Canonical), None, NOW).unwrap();
    b.coordinator.mutate_at(&b.handle, &source_id, MutationKind::Accept, None, NOW).unwrap();
    b.coordinator.mutate_at(&b.handle, &source_id, MutationKind::Contest, None, NOW).unwrap();
    let content = b.store.get_drawer(&source_id).unwrap().unwrap().content;
    let key = Uuid::parse_str(&source_id).unwrap();
    // Each record carries a clock ahead of B's local writes, so only LocusKit S-3 refuses it.
    let clock = |sequence: &mut i64| { *sequence += 1; HLC { physical_time: SystemTime::now()
        .duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 + 5_000, logical_count: *sequence as i32, node_id: 14 } };

    let mut expunged = rows(&a, "drawers").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap().values;
    let adjective = match expunged.get("adjectiveBitmap") { Some(TypedValue::Bitmap(v) | TypedValue::Int(v)) => *v, _ => 0 };
    expunged.insert("adjectiveBitmap".into(), TypedValue::Bitmap((adjective & !63)
        | substrate_types::RowState::Tombstoned as i64 | (1 << 26)));
    expunged.insert("content".into(), TypedValue::Text(String::new()));
    a.engine.enqueue(SyncRecord::new("drawers", SyncEventKind::Update, key, Some(SyncValueMap::from_typed(expunged)),
        clock(&mut sequence), manifest().schema_version, KIT)).unwrap();
    assert_eq!(a.engine.push().unwrap().pushed, 1);
    let receipt = b.engine.pull().unwrap();
    assert_eq!((receipt.pulled, receipt.conflicts), (0, 1), "the peer's expunge is refused and counted");

    a.engine.enqueue(SyncRecord::new_tombstone("drawers", key, clock(&mut sequence), manifest().schema_version, KIT)).unwrap();
    assert_eq!(a.engine.push().unwrap().pushed, 1);
    let receipt = b.engine.pull().unwrap();
    assert_eq!((receipt.pulled, receipt.conflicts), (0, 1), "the peer's tombstone is refused and counted");

    let held = b.store.get_drawer(&source_id).unwrap().expect("the ever-accepted drawer survives");
    assert_eq!(held.content, content, "its content is as it was");
    assert!(held.tombstoned_at.is_none());
    let deleted = rows(&b, "_fed_sync_meta").into_iter().filter(|row| row.get("is_deleted") == Some(&TypedValue::Int(1))
        && matches!(row.get("primary_key"), Some(TypedValue::Text(k)) if k.eq_ignore_ascii_case(&source_id))).count();
    assert_eq!(deleted, 0, "no tombstone HLC for the refused delete");
}
