// codechi:test rit
use super::*;
use crate::drawer::Drawer;
use crate::drawer_fingerprint::uuid_text;
use crate::drawer_fingerprint::EstateFingerprintFamilies;
use crate::node_bundle_store::{BundleKind, NodeBundleStore};
use persistence_kit::inmemory::InMemoryStorage;
use std::sync::Arc;
use substrate_kernel::kernel::ScalarKernel;
use substrate_kernel::kernel::SubstrateKernel;
use substrate_types::count_vector::CountVector256;
use uuid::Uuid;

fn drawer_at(id: &str, wing: &str, room: &str) -> Drawer {
    // The fingerprint derivation reads adjective / operational /
    // provenance / udc / wikidata_qid / lineage_id; each drawer has
    // a distinct id and `Drawer::new` assigns a fresh random
    // lineage_id, so each test drawer gets a distinct fingerprint.
    let mut d = Drawer::new(id, "content", "test-parent", "alice", 0, "test-v1");
    // wing/room are resolved from node tree, not stored on Drawer.
    // The bundle materializer tests only need distinct drawers with different
    // parent_node_ids; the actual wing/room names are irrelevant here.
    d.parent_node_id = format!("node-{}-{}", wing, room);
    d
}

fn make_materializer<'a>(
    bundles: &'a NodeBundleStore,
    families: &'a EstateFingerprintFamilies,
) -> BundleMaterializer<'a, ScalarKernel> {
    BundleMaterializer::new(bundles, families, ScalarKernel::new())
}

#[test]
fn materialize_room_folds_active_drawers_into_count_vector() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let bundles = NodeBundleStore::new(storage).unwrap();
    let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
    let m = make_materializer(&bundles, &families);

    let d1 = drawer_at("d1", "w", "r");
    let d2 = drawer_at("d2", "w", "r");
    let active = [&d1, &d2];

    let cv = m.materialize_room("w", "r", &active, 100).unwrap();
    assert_eq!(cv.n(), 2);

    // The fold equals the direct kernel application; the stored
    // row equals the returned count-vector.
    let kernel = ScalarKernel::new();
    let fps: Vec<_> = active.iter().map(|d| families.fingerprint(d)).collect();
    let direct = kernel.count_fold_256(&fps);
    assert_eq!(cv, direct);

    let stored = bundles.get("w", "r", BundleKind::ActiveA).unwrap().unwrap();
    assert_eq!(stored, cv);
}

#[test]
fn materialize_room_with_empty_set_writes_zero_vector() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let bundles = NodeBundleStore::new(storage).unwrap();
    let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
    let m = make_materializer(&bundles, &families);

    let cv = m.materialize_room("w", "r", &[], 10).unwrap();
    assert_eq!(cv.n(), 0);
    assert_eq!(cv, CountVector256::zero());

    let stored = bundles.get("w", "r", BundleKind::ActiveA).unwrap().unwrap();
    assert_eq!(stored, CountVector256::zero());
}

#[test]
fn roll_up_wing_merges_room_bundles_by_associativity() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let bundles = NodeBundleStore::new(storage).unwrap();
    let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
    let m = make_materializer(&bundles, &families);

    let d1 = drawer_at("d1", "w", "rA");
    let d2 = drawer_at("d2", "w", "rB");
    let d3 = drawer_at("d3", "w", "rB");
    m.materialize_room("w", "rA", &[&d1], 1).unwrap();
    m.materialize_room("w", "rB", &[&d2, &d3], 2).unwrap();
    let rollup = m.roll_up_wing("w", 3).unwrap();

    // Rolling up equals the direct fold of every active drawer in
    // the wing (count-vector associativity).
    let kernel = ScalarKernel::new();
    let all_fps: Vec<_> = [&d1, &d2, &d3]
        .iter()
        .map(|d| families.fingerprint(d))
        .collect();
    let direct = kernel.count_fold_256(&all_fps);
    assert_eq!(rollup, direct);
    assert_eq!(rollup.n(), 3);

    // The roll-up is stored under the wing-rollup room key.
    let stored = bundles
        .get("w", NodeBundleStore::WING_ROLLUP_ROOM, BundleKind::ActiveA)
        .unwrap()
        .unwrap();
    assert_eq!(stored, rollup);
}

#[test]
fn roll_up_wing_with_no_rooms_is_zero_vector() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let bundles = NodeBundleStore::new(storage).unwrap();
    let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
    let m = make_materializer(&bundles, &families);

    let cv = m.roll_up_wing("w-empty", 1).unwrap();
    assert_eq!(cv, CountVector256::zero());
}

#[test]
fn materialize_room_is_last_write_wins() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let bundles = NodeBundleStore::new(storage).unwrap();
    let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
    let m = make_materializer(&bundles, &families);

    let d1 = drawer_at("d1", "w", "r");
    let d2 = drawer_at("d2", "w", "r");
    // First write: two drawers.
    let _ = m.materialize_room("w", "r", &[&d1, &d2], 1).unwrap();
    // Second write: one drawer (membership shrunk).
    let cv2 = m.materialize_room("w", "r", &[&d1], 2).unwrap();

    assert_eq!(cv2.n(), 1);
    let stored = bundles.get("w", "r", BundleKind::ActiveA).unwrap().unwrap();
    assert_eq!(stored, cv2);
}
