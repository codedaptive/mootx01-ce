// codechi:test zit
//! The encoding table and the nearest and farthest dot orders of the fixture.

use super::*;

/// Encoder and decoder, value by value: negatives, both zeros, subnormals,
/// near-ties and infinity.
#[test]
fn encoding_table_round_trips_and_orders() {
    let root = load_root();
    let entries = root["encoding"].as_array().expect("encoding");
    let mut previous: Option<i32> = None;
    for e in entries {
        let note = e["note"].as_str().expect("note");
        let distance = f32::from_bits(hex32(&e["distance_bits"]));
        let raw = e["raw"].as_i64().expect("raw") as i32;
        assert_eq!(DenseHit::encode_float_distance(distance), raw, "{note}: encode");
        assert_eq!(DenseHit::decode_float_distance(raw).to_bits(), hex32(&e["decoded_bits"]),
                   "{note}: decode");
        if let Some(p) = previous {
            assert!(p <= raw, "{note}: raw order must follow float order ({p} then {raw})");
        }
        previous = Some(raw);
    }
}

/// Nearest: the engine's order, the raw values and the decoded distances
/// match the fixture, and the raw values are strictly ascending, so a sort
/// on `raw_distance` (DenseHit's own `Ord`) reproduces the engine's order.
#[test]
fn nearest_dot_orders_negative_zero_and_near_tied_distances() {
    let fx = load_fixture();
    let idx = built_index(&fx);
    let probe = VectorPayload::from_f32(&fx.probe);
    let hits = idx.search(&probe, DenseMetric::DOT, fx.candidates.len(), None).expect("search");

    let expected_ids: Vec<String> = fx.expected_nearest.iter().map(|e| e.item_id.clone()).collect();
    assert_eq!(ids(&hits), expected_ids, "nearest order");
    for (h, e) in hits.iter().zip(&fx.expected_nearest) {
        assert_eq!(h.raw_distance, e.raw, "{}: raw_distance", e.item_id);
        assert_eq!(h.float_distance().expect("float metric").to_bits(), e.distance_bits,
                   "{}: decoded distance", e.item_id);
    }
    for w in hits.windows(2) {
        assert!(w[0].raw_distance < w[1].raw_distance,
                "raw_distance must be strictly ascending: {} then {} ({} then {})",
                w[0].key.item_id, w[1].key.item_id, w[0].raw_distance, w[1].raw_distance);
    }
    let mut resorted = hits.clone();
    resorted.sort();
    assert_eq!(ids(&resorted), expected_ids, "DenseHit Ord must agree with the engine order");
}

/// Farthest: the exact reverse, with raw values strictly descending.
#[test]
fn farthest_dot_orders_negative_zero_and_near_tied_distances() {
    let fx = load_fixture();
    let idx = built_index(&fx);
    let probe = VectorPayload::from_f32(&fx.probe);
    let hits = idx.search_farthest(&probe, DenseMetric::DOT, fx.candidates.len(), None)
        .expect("search_farthest");
    assert_eq!(ids(&hits), fx.expected_farthest_order, "farthest order");
    for w in hits.windows(2) {
        assert!(w[0].raw_distance > w[1].raw_distance,
                "farthest raw_distance must be strictly descending: {} then {}",
                w[0].raw_distance, w[1].raw_distance);
    }
}
