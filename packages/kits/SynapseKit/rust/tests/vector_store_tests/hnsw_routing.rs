// codechi:test rit
//! find_nearest_float routes through HNSW above the threshold; a non-cosine metric
//! takes the exact index.

use super::*;

/// `find_nearest_float` routes through HNSW above the activation threshold.
///
/// Uses a low HNSW threshold (10) so 20 inserts suffice to
/// activate the approximate index. At n=20 the efSearch=50 beam exceeds the
/// corpus size, making HNSW behave as an exact scan — results are rank-correct.
/// The probe is item-0's vector, so item-0 must rank first.
#[test]
fn find_nearest_float_routes_through_hnsw_above_threshold() {
    use synapsekit::VectorPayload;
    use std::sync::Arc;
    use persistence_kit::inmemory::InMemoryStorage;
    use uuid::Uuid;

    let storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    // Threshold of 10: 20 inserts will cross it and activate HNSW.
    let store = VectorStore::open_with_hnsw_threshold(storage, 10)
        .expect("open_with_hnsw_threshold");

    // Seed a deterministic PRNG to generate reproducible float vectors.
    let mut state: u64 = 0x12345678_ABCDEF00;
    let next_f32 = |s: &mut u64| -> f32 {
        *s = s.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z = z ^ (z >> 31);
        // Map to [0, 1) then to [-1, 1).
        let u = (z >> 11) as f32 / (1u64 << 53) as f32;
        u * 2.0 - 1.0
    };

    let dim = 8_usize;
    let filed_at: i64 = 1_700_000_000;
    let model_id = "cross-model";
    let mut first_vector: Option<Vec<f32>> = None;

    for i in 0..20usize {
        let v: Vec<f32> = (0..dim).map(|_| next_f32(&mut state)).collect();
        if i == 0 {
            first_vector = Some(v.clone());
        }
        let payload = VectorPayload::from_f32(&v);
        store.add_payload(
            &format!("item-{i}"), 0, &payload, model_id, "1", filed_at,
        ).expect("add_payload");
    }

    // Probe is item-0's vector: it must rank first under cosine distance.
    let probe = first_vector.unwrap();
    let results = store.find_nearest_float(&probe, model_id, 5, FloatMetric::Cosine)
        .expect("find_nearest_float");

    assert!(!results.is_empty(), "find_nearest_float must return results after HNSW crossover");
    assert_eq!(results[0].item_id, "item-0",
        "probe direction must rank nearest after HNSW routing activates at threshold 10");
}

/// The graph serves cosine requests only (SPEC B-13d). Example:
/// item-0 is the probe scaled by 4 (cosine distance 0, L2 distance large),
/// item-1 the probe plus a small perturbation (L2 nearest). An L2 request
/// above the threshold must rank item-1 first, which only the exact index
/// does; a cosine request ranks item-0 first.
#[test]
fn non_cosine_metric_above_threshold_takes_the_exact_index() {
    use synapsekit::VectorPayload;
    use std::sync::Arc;
    use persistence_kit::inmemory::InMemoryStorage;
    use uuid::Uuid;

    let storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = VectorStore::open_with_hnsw_threshold(storage, 10)
        .expect("open_with_hnsw_threshold");
    let mut state: u64 = 0x0BADF00D_0000BEEF;
    let next_f32 = |s: &mut u64| -> f32 {
        *s = s.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z = z ^ (z >> 31);
        let u = (z >> 11) as f32 / (1u64 << 53) as f32;
        u * 2.0 - 1.0
    };
    let dim = 8_usize;
    let base: Vec<f32> = (0..dim).map(|_| next_f32(&mut state)).collect();
    let model_id = "metric-model";
    for i in 0..20usize {
        let v: Vec<f32> = if i == 0 {
            base.iter().map(|x| x * 4.0).collect()
        } else if i == 1 {
            base.iter().enumerate().map(|(k, x)| x + if k % 2 == 0 { 0.01 } else { -0.01 }).collect()
        } else {
            (0..dim).map(|_| next_f32(&mut state)).collect()
        };
        store.add_payload(&format!("item-{i}"), 0, &VectorPayload::from_f32(&v), model_id, "1", 1_700_000_000)
            .expect("add_payload");
    }
    let l2 = store.find_nearest_float(&base, model_id, 3, FloatMetric::L2).expect("find_nearest_float l2");
    assert_eq!(l2[0].item_id, "item-1", "L2 nearest is the perturbed copy, not the scaled one");
    let cosine = store.find_nearest_float(&base, model_id, 3, FloatMetric::Cosine).expect("find_nearest_float cosine");
    assert_eq!(cosine[0].item_id, "item-0", "cosine nearest is the scaled copy");
}
