// codechi:test zit
//! Unit tests of `DenseHit`.

use super::*;
use crate::engine::metric::DenseMetric;

fn key(item_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, "m", "1")
}

#[test]
fn hamming_distance_returns_some_for_binary() {
    let hit = DenseHit { key: key("a"), raw_distance: 7, metric: DenseMetric::HAMMING };
    assert_eq!(hit.hamming_distance(), Some(7));
    assert_eq!(hit.float_distance(), None);
}

#[test]
fn float_distance_returns_some_for_float() {
    let raw = DenseHit::encode_float_distance(1.5);
    let hit = DenseHit { key: key("a"), raw_distance: raw, metric: DenseMetric::COSINE };
    assert_eq!(hit.float_distance(), Some(1.5_f32));
    assert_eq!(hit.hamming_distance(), None);
}

#[test]
fn float_encoding_orders_signed_distances() {
    // Ascending as floats, so the encodings must ascend as integers.
    let ascending = [f32::NEG_INFINITY, -2.0, -0.5000001, -0.5, -1e-45, 0.0,
                     1e-45, 0.5, 0.5000001, 2.0, f32::INFINITY];
    let raws: Vec<i32> = ascending.iter().map(|&d| DenseHit::encode_float_distance(d)).collect();
    for w in raws.windows(2) {
        assert!(w[0] < w[1], "{} then {}", w[0], w[1]);
    }
    for &d in &ascending {
        let back = DenseHit::decode_float_distance(DenseHit::encode_float_distance(d));
        assert_eq!(back.to_bits(), d.to_bits());
    }
}

#[test]
fn negative_zero_encodes_as_positive_zero() {
    assert_eq!(DenseHit::encode_float_distance(-0.0), 0);
    assert_eq!(DenseHit::encode_float_distance(0.0), 0);
    assert_eq!(DenseHit::decode_float_distance(0).to_bits(), 0.0_f32.to_bits());
}

#[test]
fn ordering_by_raw_distance_ascending() {
    let near = DenseHit { key: key("b"), raw_distance: 1, metric: DenseMetric::HAMMING };
    let far  = DenseHit { key: key("a"), raw_distance: 9, metric: DenseMetric::HAMMING };
    assert!(near < far);
}

#[test]
fn equal_distance_tiebreak_by_key_ascending() {
    let lhs = DenseHit { key: key("x"), raw_distance: 5, metric: DenseMetric::HAMMING };
    let rhs = DenseHit { key: key("y"), raw_distance: 5, metric: DenseMetric::HAMMING };
    // "x" < "y" → lhs < rhs
    assert!(lhs < rhs);
}
