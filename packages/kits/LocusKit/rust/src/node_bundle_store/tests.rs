// codechi:test rit
use super::*;
use crate::error::LocusKitError;
use std::sync::Arc;
use substrate_types::count_vector::CountVector256;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

fn open_store() -> NodeBundleStore {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    NodeBundleStore::new(storage).unwrap()
}

fn cv_with(counts: &[(usize, u32)], n: u32) -> CountVector256 {
    let mut arr = [0u32; 256];
    for &(idx, c) in counts {
        arr[idx] = c;
    }
    CountVector256::from_parts(arr, n)
}

#[test]
fn bundle_kind_round_trips_through_column_value() {
    assert_eq!(BundleKind::ActiveA.as_str(), "A");
    assert_eq!(BundleKind::DepartedB.as_str(), "B");
    assert_eq!(BundleKind::from_str("A"), Some(BundleKind::ActiveA));
    assert_eq!(BundleKind::from_str("B"), Some(BundleKind::DepartedB));
    assert_eq!(BundleKind::from_str("Z"), None);
}

#[test]
fn encode_counts_is_exactly_1024_bytes_le() {
    let cv = cv_with(&[(0, 0x01020304)], 1);
    let bytes = NodeBundleStore::encode_counts(&cv);
    assert_eq!(bytes.len(), 256 * 4);
    // bit 0 → first four bytes little-endian
    assert_eq!(&bytes[0..4], &[0x04, 0x03, 0x02, 0x01]);
    // all other slots zero
    for j in 1..256 {
        assert_eq!(&bytes[j * 4..j * 4 + 4], &[0, 0, 0, 0]);
    }
}

#[test]
fn decode_counts_round_trips_through_encode() {
    let cv = cv_with(&[(0, 1), (1, 2), (2, 3), (255, u32::MAX)], 17);
    let bytes = NodeBundleStore::encode_counts(&cv);
    let back = NodeBundleStore::decode_counts(&bytes, 17).unwrap();
    assert_eq!(back, cv);
}

#[test]
fn decode_counts_rejects_short_blob() {
    let err = NodeBundleStore::decode_counts(&[0u8; 16], 0).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => assert!(msg.contains("1024")),
        other => panic!("unexpected error: {:?}", other),
    }
}

#[test]
fn get_on_unknown_node_returns_none() {
    let s = open_store();
    assert_eq!(
        s.get("missing-wing", "missing-room", BundleKind::ActiveA)
            .unwrap(),
        None
    );
}

#[test]
fn put_then_get_round_trips_the_count_vector() {
    let s = open_store();
    let cv = cv_with(&[(0, 5), (100, 7), (255, 11)], 13);
    s.put("w", "r", BundleKind::ActiveA, &cv, 100).unwrap();
    let back = s.get("w", "r", BundleKind::ActiveA).unwrap().unwrap();
    assert_eq!(back, cv);
}

#[test]
fn put_is_last_write_wins() {
    let s = open_store();
    let cv1 = cv_with(&[(0, 1)], 1);
    let cv2 = cv_with(&[(0, 9), (1, 2)], 11);
    s.put("w", "r", BundleKind::ActiveA, &cv1, 1).unwrap();
    s.put("w", "r", BundleKind::ActiveA, &cv2, 2).unwrap();
    let back = s.get("w", "r", BundleKind::ActiveA).unwrap().unwrap();
    assert_eq!(back, cv2);
}

#[test]
fn put_keys_on_bundle_kind() {
    let s = open_store();
    let cv_a = cv_with(&[(0, 1)], 1);
    let cv_b = cv_with(&[(1, 2)], 3);
    s.put("w", "r", BundleKind::ActiveA, &cv_a, 1).unwrap();
    s.put("w", "r", BundleKind::DepartedB, &cv_b, 2).unwrap();
    assert_eq!(s.get("w", "r", BundleKind::ActiveA).unwrap().unwrap(), cv_a);
    assert_eq!(
        s.get("w", "r", BundleKind::DepartedB).unwrap().unwrap(),
        cv_b
    );
}

#[test]
fn rooms_excludes_wing_rollup_and_orders_by_room() {
    let s = open_store();
    s.put("w1", "rA", BundleKind::ActiveA, &cv_with(&[(0, 1)], 1), 1)
        .unwrap();
    s.put("w1", "rB", BundleKind::ActiveA, &cv_with(&[(1, 1)], 1), 2)
        .unwrap();
    // Wing-level roll-up row — must be excluded.
    s.put(
        "w1",
        NodeBundleStore::WING_ROLLUP_ROOM,
        BundleKind::ActiveA,
        &cv_with(&[(2, 1)], 1),
        3,
    )
    .unwrap();
    // Different wing — must be excluded.
    s.put("w2", "rC", BundleKind::ActiveA, &cv_with(&[(3, 1)], 1), 4)
        .unwrap();

    let rooms = s.rooms("w1", BundleKind::ActiveA).unwrap();
    assert_eq!(rooms.len(), 2);
    assert_eq!(rooms[0].room, "rA");
    assert_eq!(rooms[1].room, "rB");
}

#[test]
fn rooms_filters_on_bundle_kind() {
    let s = open_store();
    s.put("w", "rA", BundleKind::ActiveA, &cv_with(&[(0, 1)], 1), 1)
        .unwrap();
    s.put("w", "rA", BundleKind::DepartedB, &cv_with(&[(1, 1)], 1), 2)
        .unwrap();
    s.put("w", "rB", BundleKind::DepartedB, &cv_with(&[(2, 1)], 1), 3)
        .unwrap();

    let active = s.rooms("w", BundleKind::ActiveA).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].room, "rA");

    let departed = s.rooms("w", BundleKind::DepartedB).unwrap();
    assert_eq!(departed.len(), 2);
}
