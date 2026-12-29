// codechi:test zit
//! `FloatScanTopK` order, retention and k = 0.

use super::*;

#[test]
fn top_k_orders_ties_by_hash_then_item_then_index() {
    let mut top = FloatScanTopK::new(10, true);
    // Same distance, so the payload hash decides; same payload bytes, so
    // the hash is equal and the item id, then the vector index, decide.
    let payload = bytes_of(&[1.0, 2.0]);
    top.offer(0.5, &payload, "b", 0);
    top.offer(0.5, &payload, "a", 1);
    top.offer(0.5, &payload, "a", 0);
    top.offer(0.25, &payload, "z", 0);
    let ids: Vec<String> = top.into_matches().into_iter().map(|(_, id)| id).collect();
    assert_eq!(ids, vec!["z", "a", "a", "b"]);
}

#[test]
fn top_k_keeps_the_k_best_for_nearest_and_farthest() {
    let payload = bytes_of(&[0.0]);
    let mut near = FloatScanTopK::new(2, true);
    let mut far = FloatScanTopK::new(2, false);
    for (i, d) in [3.0f32, 1.0, 2.0, 5.0, 4.0].iter().enumerate() {
        near.offer(*d, &payload, &format!("i{i}"), 0);
        far.offer(*d, &payload, &format!("i{i}"), 0);
    }
    let near: Vec<f32> = near.into_matches().into_iter().map(|(d, _)| d).collect();
    let far: Vec<f32> = far.into_matches().into_iter().map(|(d, _)| d).collect();
    assert_eq!(near, vec![1.0, 2.0]);
    assert_eq!(far, vec![5.0, 4.0]);
}

#[test]
fn top_k_of_zero_retains_nothing() {
    let mut top = FloatScanTopK::new(0, true);
    top.offer(0.0, &[0u8; 4], "a", 0);
    assert!(top.is_empty());
}
