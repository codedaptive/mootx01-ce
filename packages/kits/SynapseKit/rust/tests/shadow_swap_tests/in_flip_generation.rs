// codechi:test zit
//! A binary result read during a flip carries the generation of its rows.

use super::*;

/// A binary result made inside an open flip tags each hit with the generation
/// of the row it was built from. The store reads `serving_generation` before
/// the flip, so it holds 0 for every model while its binary index stays
/// unbuilt; the hook's query then builds that index from the uncommitted
/// generation. Each in-flip hit must carry its row's generation (`new-*` 1,
/// `old-*` 0), and after the rollback the binary lane serves generation 0.
///
/// Falsification: tagging in-flip hits with the generation cached before the
/// flip labels `new-*` rows with generation 0.
#[test]
fn in_flip_binary_result_carries_the_generation_of_its_rows() {
    const MODEL_B: &str = "shadow-model-b-tag";
    let models = [MODEL_A, MODEL_B];
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    {
        let builder = VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
            .expect("open builder");
        let mut rng = SplitMix64SW::new(230);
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

    let probe = random_engram(&mut SplitMix64SW::new(231));
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    for model in models {
        assert_eq!(store.serving_generation(model).unwrap(), 0, "{model} serves 0 before the flip");
    }
    let hits_during_flip = Arc::new(std::sync::Mutex::new(Vec::new()));
    {
        let weak = Arc::downgrade(&store);
        let hits_during_flip = hits_during_flip.clone();
        *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during publish");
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
        "the binary queries during the flip must see the uncommitted generation; got {:?}", id_gens(&during));
    assert!(during.iter().all(|h| h.generation == if h.item_id.starts_with("new-") { 1 } else { 0 }),
        "each in-flip hit carries the generation of its row; got {:?}", id_gens(&during));

    for model in models {
        let hits = store.find_nearest(&probe, model, 8).unwrap();
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|h| h.item_id.starts_with("old-") && h.generation == 0),
            "{model} binary lane serves the committed generation; got {:?}", id_gens(&hits));
    }
}
