// codechi:test zit
//! A rolled-back flip leaves no cached generation.

use super::*;

/// The SQLite connection is shared, so a registry read made while the flip's
/// transaction is open sees the uncommitted flip. The flip then rolls back;
/// the store must not keep the value that read returned, nor any index built
/// from it.
///
/// Inside the flip the hook reads the serving generation, then queries each
/// model on both lanes: the binary query builds the unbuilt binary index and
/// the float query builds the float index, both from the uncommitted
/// generation. After the rollback both lanes must serve generation 0 again.
///
/// Falsification: marking the binary index built regardless of the flip, or
/// caching the float index built inside it, serves `new-*` rows after the
/// rollback.
#[test]
fn rolled_back_flip_leaves_no_cached_generation() {
    const MODEL_B: &str = "shadow-model-b-cache";
    let models = [MODEL_A, MODEL_B];
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    {
        let builder = VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
            .expect("open builder");
        for (m, model) in models.iter().enumerate() {
            let mut rng = SplitMix64SW::new(150 + m as u64);
            for i in 0..4 {
                let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
                builder.add_payload(&format!("old-{model}-{i}"), 0, &VectorPayload::from_f32(&floats), model, "v1", FILED_AT)
                    .expect("serving add");
                builder.add_payload(&format!("old-{model}-bin-{i}"), 0, &VectorPayload::from_engram(&random_engram(&mut rng)),
                    model, "v1", FILED_AT)
                    .expect("serving binary add");
            }
        }
        builder.begin_shadow_generation(&models).expect("begin");
        for (m, model) in models.iter().enumerate() {
            let mut rng = SplitMix64SW::new(160 + m as u64);
            for i in 0..4 {
                let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
                builder.add_payload(&format!("new-{model}-{i}"), 0, &VectorPayload::from_f32(&floats), model, "v1", FILED_AT)
                    .expect("shadow add");
                builder.add_payload(&format!("new-{model}-bin-{i}"), 0, &VectorPayload::from_engram(&random_engram(&mut rng)),
                    model, "v1", FILED_AT)
                    .expect("shadow binary add");
            }
        }
    }

    let float_probe = [0.5, -0.5, 0.25, 0.1];
    let binary_probe = random_engram(&mut SplitMix64SW::new(190));
    // Opened after the begin, so its registry caches start empty, its binary
    // index is unbuilt and it holds no float index: every read during the flip
    // goes to the table.
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let hits_during_flip = Arc::new(std::sync::Mutex::new(Vec::new()));
    {
        let weak = Arc::downgrade(&store);
        let seen = seen.clone();
        let hits_during_flip = hits_during_flip.clone();
        *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during publish");
            for model in models {
                seen.lock().unwrap().push(store.serving_generation(model).expect("read during flip"));
            }
            for model in models {
                let mut hits = store.find_nearest(&binary_probe, model, 8).expect("binary query during flip");
                hits.extend(store.find_nearest_float(&float_probe, model, 8, FloatMetric::Cosine)
                    .expect("float query during flip"));
                hits_during_flip.lock().unwrap().extend(hits);
            }
        }));
    }
    armed.store(true, Ordering::Release);
    assert!(store.publish_shadow_generation(&models).is_err(), "the armed fault rolls the flip back");
    armed.store(false, Ordering::Release);
    let read_during_flip = seen.lock().unwrap().clone();
    assert!(read_during_flip.contains(&1), "the read during the flip must see the uncommitted flip; got {read_during_flip:?}");
    let during = hits_during_flip.lock().unwrap().clone();
    assert!(during.iter().any(|h| h.item_id.starts_with("new-") && h.item_id.contains("-bin-")),
        "the binary queries during the flip must see the uncommitted generation; got {:?}", id_gens(&during));
    assert!(during.iter().any(|h| h.item_id.starts_with("new-") && !h.item_id.contains("-bin-")),
        "the float queries during the flip must see the uncommitted generation; got {:?}", id_gens(&during));

    for model in models {
        assert_eq!(store.serving_generation(model).unwrap(), 0, "{model} after rollback");
        let hits = store.find_nearest_float(&float_probe, model, 8, FloatMetric::Cosine).unwrap();
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|h| h.item_id.starts_with("old-") && h.generation == 0),
            "{model} float lane serves the committed generation; got {:?}", id_gens(&hits));
        let hits = store.find_nearest(&binary_probe, model, 8).unwrap();
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|h| h.item_id.starts_with("old-") && h.generation == 0),
            "{model} binary lane serves the committed generation; got {:?}", id_gens(&hits));
    }
}
