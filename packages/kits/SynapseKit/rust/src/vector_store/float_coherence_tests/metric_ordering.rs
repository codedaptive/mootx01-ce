// codechi:test rit
//! Float-coherence tests: each metric's ordering and the bounded tie edge.

use super::*;

/// SPEC B-13: cosine and L2 select different nearest rows.
#[test]
fn cosine_and_l2_pick_different_top1() {
    for residency in [ResidencyHint::RamResident, ResidencyHint::DiskBacked] {
        let (_scratch, store) = open_store(residency);
        add(&store, "v-a", &[0.01, 0.0], "m", "1");
        add(&store, "v-b", &[0.9, 0.1], "m", "1");
        let cosine = store.find_nearest_float(&[1.0, 0.0], "m", 2, FloatMetric::Cosine).unwrap();
        let l2 = store.find_nearest_float(&[1.0, 0.0], "m", 2, FloatMetric::L2).unwrap();
        assert_eq!(ids(&cosine).first().map(String::as_str), Some("v-a"), "{residency:?}");
        assert_eq!(ids(&l2).first().map(String::as_str), Some("v-b"), "{residency:?}");
    }
}

/// SPEC B-13: dot and cosine select different nearest rows.
#[test]
fn dot_and_cosine_pick_different_top1() {
    for residency in [ResidencyHint::RamResident, ResidencyHint::DiskBacked] {
        let (_scratch, store) = open_store(residency);
        add(&store, "v-h", &[10.0, 0.0], "m", "1");
        add(&store, "v-i", &[0.5, 0.5], "m", "1");
        let cosine = store.find_nearest_float(&[1.0, 1.0], "m", 2, FloatMetric::Cosine).unwrap();
        let dot = store.find_nearest_float(&[1.0, 1.0], "m", 2, FloatMetric::Dot).unwrap();
        assert_eq!(ids(&cosine).first().map(String::as_str), Some("v-i"), "{residency:?}");
        assert_eq!(ids(&dot).first().map(String::as_str), Some("v-h"), "{residency:?}");
    }
}

/// SPEC B-13: farthest ranking uses the selected metric.
#[test]
fn l2_farthest_ranks_the_farthest_row_first() {
    for residency in [ResidencyHint::RamResident, ResidencyHint::DiskBacked] {
        let (_scratch, store) = open_store(residency);
        add(&store, "v-a", &[0.01, 0.0], "m", "1");
        add(&store, "v-b", &[0.9, 0.1], "m", "1");
        let l2 = store.find_farthest_float(&[1.0, 0.0], "m", 2, FloatMetric::L2).unwrap();
        let cosine = store.find_farthest_float(&[1.0, 0.0], "m", 2, FloatMetric::Cosine).unwrap();
        assert_eq!(ids(&l2).first().map(String::as_str), Some("v-a"), "{residency:?}");
        assert_eq!(ids(&cosine).first().map(String::as_str), Some("v-b"), "{residency:?}");
    }
}

/// SPEC B-13c and C-SIG: admitted ties use hash then id at the bounded edge.
#[test]
fn admitted_float_tie_order_holds_at_the_bounded_edge() {
    let p1 = [0.0, 0.5, 0.0, 0.0];
    let p2 = [0.0, 0.0, 0.5, 0.0];
    let h1 = crate::engine::fnv1a64(&VectorPayload::from_f32(&p1).bytes);
    let h2 = crate::engine::fnv1a64(&VectorPayload::from_f32(&p2).bytes);
    assert_ne!(h1, h2);
    let (low, high) = if h1 < h2 { (p1, p2) } else { (p2, p1) };
    let equal = [0.8, 0.6, 0.0, 0.0];
    let cases: [(&[&str], [&str; 3], bool); 2] = [
        (&["tie-z", "tie-c", "tie-m", "tie-b", "tie-y", "tie-a"], ["tie-a", "tie-b", "tie-c"], false),
        (&["z-low-a", "z-low-b", "z-low-c", "z-low-d", "a-high-a", "a-high-b", "a-high-c", "a-high-d"],
            ["z-low-a", "z-low-b", "z-low-c"], true),
    ];
    for residency in [ResidencyHint::RamResident, ResidencyHint::DiskBacked] {
        for (row_ids, expected, distinct) in cases {
            for reverse in [false, true] {
                let (_scratch, store) = open_store(residency);
                add(&store, "denied-better", &[1.0, 0.0, 0.0, 0.0], "m", "1");
                let mut order = row_ids.to_vec();
                if reverse { order.reverse(); }
                for id in order {
                    let payload = if !distinct { &equal } else if id.starts_with("z-low-") { &low } else { &high };
                    add(&store, id, payload, "m", "1");
                }
                for k in [3, 1] {
                    let hits = store.find_nearest_float_accepting(
                        &[1.0, 0.0, 0.0, 0.0], "m", k, FloatMetric::Cosine,
                        &|id| id != "denied-better",
                    ).unwrap();
                    assert_eq!(ids(&hits), expected[..k], "{residency:?}, reverse={reverse}, k={k}");
                }
            }
        }
    }
}
