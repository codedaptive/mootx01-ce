// codechi:test zit
//! A rolled-back flip keeps no binary index or HNSW graph rebuilt during it.

use super::*;

/// The binary index rebuilt from the table inside a flip follows the same
/// rule. Inside the flip the hook runs `reclaim_whole_record_float_rows`
/// (the store holds binary rows only, so it deletes nothing), which rebuilds
/// the binary index from the uncommitted generation, then queries each model.
/// After the rollback the binary lane must serve generation 0 again.
///
/// Falsification: marking the rebuilt index built regardless of the flip
/// serves `new-*` rows after the rollback.
#[test]
fn rolled_back_flip_keeps_no_binary_index_rebuilt_during_it() {
    const MODEL_B: &str = "shadow-model-b-rebuild";
    let models = [MODEL_A, MODEL_B];
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    {
        let builder = VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
            .expect("open builder");
        let mut rng = SplitMix64SW::new(210);
        for prefix in ["old", "new"] {
            if prefix == "new" {
                builder.begin_shadow_generation(&models).expect("begin");
            }
            for model in models {
                for i in 0..4 {
                    builder.add_payload(&format!("{prefix}-{model}-{i}"), 0,
                        &VectorPayload::from_engram(&random_engram(&mut rng)), model, "v1", FILED_AT)
                        .expect("binary add");
                }
            }
        }
    }

    let probe = random_engram(&mut SplitMix64SW::new(211));
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    let hits_during_flip = Arc::new(std::sync::Mutex::new(Vec::new()));
    {
        let weak = Arc::downgrade(&store);
        let hits_during_flip = hits_during_flip.clone();
        *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during publish");
            assert_eq!(store.reclaim_whole_record_float_rows().expect("rebuild during flip"), (0, 0),
                "a binary-only store has no float or graph rows to reclaim");
            for model in models {
                hits_during_flip.lock().unwrap()
                    .extend(store.find_nearest(&probe, model, 8).expect("binary query during flip"));
            }
        }));
    }
    armed.store(true, Ordering::Release);
    assert!(store.publish_shadow_generation(&models).is_err(), "the armed fault rolls the flip back");
    armed.store(false, Ordering::Release);
    let during = hits_during_flip.lock().unwrap().clone();
    assert!(during.iter().any(|h| h.item_id.starts_with("new-")),
        "the rebuild during the flip must see the uncommitted generation; got {:?}", id_gens(&during));

    for model in models {
        let hits = store.find_nearest(&probe, model, 8).unwrap();
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|h| h.item_id.starts_with("old-") && h.generation == 0),
            "{model} binary lane serves the committed generation; got {:?}", id_gens(&hits));
    }
}

/// The HNSW graph follows the same rule as the registry caches: a graph
/// built while a flip is open is not kept. The fault fails the flip's second
/// registry write, so exactly one model has flipped when the hook runs; the
/// hook finds it and rebuilds its graph, reading the uncommitted generation
/// (the store has made no committed read to cache). After the rollback no
/// model may hold a resident graph, and every model serves generation 0.
///
/// Falsification: storing the graph the rebuild inside the flip produced
/// leaves it resident after the rollback.
#[test]
fn rolled_back_flip_keeps_no_hnsw_graph_rebuilt_during_it() {
    let models = ["shadow-model-hnsw-1", "shadow-model-hnsw-2"];
    // Above the HNSW threshold, so a rebuild builds a graph and a cosine
    // query takes the graph path.
    let count = HNSW_THRESHOLD as usize + 1;
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    {
        let builder = VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
            .expect("open builder");
        let mut rng = SplitMix64SW::new(200);
        for prefix in ["old", "new"] {
            if prefix == "new" {
                builder.begin_shadow_generation(&models).expect("begin");
            }
            for model in models {
                for i in 0..count {
                    let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
                    builder.add_payload(&format!("{prefix}-{model}-{i}"), 0, &VectorPayload::from_f32(&floats),
                        model, "v1", FILED_AT)
                        .expect("add");
                }
            }
        }
    }

    let probe = [0.5, -0.5, 0.25, 0.1];
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    let rebuilt_during_flip = Arc::new(std::sync::Mutex::new(None));
    {
        let weak = Arc::downgrade(&store);
        let rebuilt_during_flip = rebuilt_during_flip.clone();
        *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during publish");
            let flipped = models.into_iter()
                .find(|m| store.serving_generation(m).expect("read during flip") == 1)
                .expect("one model's flip is written when the fault fires");
            store.rebuild_hnsw_index(flipped).expect("rebuild during flip");
            *rebuilt_during_flip.lock().unwrap() = Some(flipped);
        }));
    }
    armed.store(true, Ordering::Release);
    assert!(store.publish_shadow_generation(&models).is_err(), "the armed fault rolls the flip back");
    armed.store(false, Ordering::Release);
    assert!(rebuilt_during_flip.lock().unwrap().is_some(), "the hook ran inside the flip");

    for model in models {
        assert!(!store.hnsw_index_resident(model), "{model}: a graph from the rolled-back generation is resident");
        assert_eq!(store.hnsw_build_count_for(model), 0, "{model}: no rebuild was kept");
        let hits = store.find_nearest_float(&probe, model, 4, FloatMetric::Cosine).unwrap();
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|h| h.item_id.starts_with("old-") && h.generation == 0),
            "{model} serves the committed generation; got {:?}", id_gens(&hits));
    }
}
