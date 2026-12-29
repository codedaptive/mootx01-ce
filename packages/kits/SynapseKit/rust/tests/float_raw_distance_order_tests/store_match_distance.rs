// codechi:test rit
//! A store match's distance is the rounded decoded distance.

use super::*;

/// The store decodes the hit's raw distance before scaling it into
/// `VectorMatch.distance`: the resident-index path (RamResident, the default)
/// and the table scan report the same rounded × 10 000 value.
#[test]
fn store_vector_match_distance_is_the_rounded_decoded_distance() {
    let fx = load_fixture();
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = VectorStore::open(storage).expect("open");
    for c in &fx.candidates {
        store.add_payload(&c.item_id, 0, &VectorPayload::from_f32(&c.vector),
                          &fx.model_id, &fx.model_version, FILED_AT)
            .expect("add float payload");
    }
    let n = fx.candidates.len();

    let nearest = store.find_nearest_float(&fx.probe, &fx.model_id, n, FloatMetric::Dot)
        .expect("find_nearest_float");
    let got: Vec<(String, i32)> = nearest.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
    let want: Vec<(String, i32)> = fx.expected_nearest.iter()
        .map(|e| (e.item_id.clone(), e.vector_match_distance)).collect();
    assert_eq!(got, want, "find_nearest_float (resident index)");

    let accepting = store.find_nearest_float_accepting(&fx.probe, &fx.model_id, n,
                                                       FloatMetric::Dot, &|_| true)
        .expect("find_nearest_float_accepting");
    let got_scan: Vec<(String, i32)> =
        accepting.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
    assert_eq!(got_scan, want, "find_nearest_float_accepting (table scan)");

    let farthest = store.find_farthest_float(&fx.probe, &fx.model_id, n, FloatMetric::Dot)
        .expect("find_farthest_float");
    let got_far: Vec<(String, i32)> =
        farthest.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
    let want_far: Vec<(String, i32)> = want.iter().rev().cloned().collect();
    assert_eq!(got_far, want_far, "find_farthest_float (resident index)");
}
