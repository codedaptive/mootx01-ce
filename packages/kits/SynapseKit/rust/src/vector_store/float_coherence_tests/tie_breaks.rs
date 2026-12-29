// codechi:test rit
//! Float-coherence tests: table-scan tie breaks and non-finite distances.

use super::*;

/// The unfiltered table-scan float search orders equal distances by content
/// hash, then key, as the resident index does.
#[test]
fn table_scan_tie_break_is_engine_order() {
    let expected = tied_engine_order();
    for residency in [ResidencyHint::DiskBacked, ResidencyHint::RamResident] {
        let (_scratch, store) = open_store(residency);
        // Insert against the expected order so a scan-order result cannot pass.
        for id in expected.iter().rev() {
            let (_, v) = TIED_ROWS.iter().find(|(row_id, _)| row_id == id).unwrap();
            add(&store, id, v, "m", "1");
        }
        let nearest = store.find_nearest_float(&[1.0, 0.0], "m", 4, FloatMetric::Cosine).unwrap();
        assert_eq!(ids(&nearest), expected, "{residency:?} nearest");
        let top2 = store.find_nearest_float(&[1.0, 0.0], "m", 2, FloatMetric::Cosine).unwrap();
        assert_eq!(ids(&top2), expected[..2], "{residency:?} nearest top-2");
        let farthest = store.find_farthest_float(&[1.0, 0.0], "m", 4, FloatMetric::Cosine).unwrap();
        assert_eq!(ids(&farthest), expected, "{residency:?} farthest");
    }
}

/// A non-finite float distance saturates to the i32 range, NaN to 0. Pins
/// the integers the Swift port must report for the same queries.
#[test]
fn non_finite_distance_saturates() {
    for residency in [ResidencyHint::RamResident, ResidencyHint::DiskBacked] {
        let (_scratch, store) = open_store(residency);
        // Finite components whose L2 difference and dot product overflow f32.
        add(&store, "far", &[-1e30, 0.0], "m", "1");
        let distances = |hits: Vec<VectorMatch>| hits.into_iter().map(|h| h.distance).collect::<Vec<_>>();

        let l2 = store.find_nearest_float(&[1e30, 0.0], "m", 1, FloatMetric::L2).unwrap();
        assert_eq!(distances(l2), [i32::MAX], "{residency:?} +inf L2");
        let l2_far = store.find_farthest_float(&[1e30, 0.0], "m", 1, FloatMetric::L2).unwrap();
        assert_eq!(distances(l2_far), [i32::MAX], "{residency:?} +inf L2 farthest");
        let dot = store.find_nearest_float(&[-1e30, 0.0], "m", 1, FloatMetric::Dot).unwrap();
        assert_eq!(distances(dot), [i32::MIN], "{residency:?} -inf dot");
        let nan = store.find_nearest_float(&[f32::NAN, 0.0], "m", 1, FloatMetric::L2).unwrap();
        assert_eq!(distances(nan), [0], "{residency:?} NaN");
    }
}
