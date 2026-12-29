// codechi:test zit
//! The publish flip window: a load installs nothing while it is open; a panic closes it.

use super::*;

/// A query-path HNSW load that reaches its install while a publish flip is
/// open installs no graph, and the query is answered by the exact index. A
/// load reads the serving generation without the state lock, so a flip open at
/// its install may have changed the rows it matched; the install is refused
/// and the next query loads again.
///
/// A cosine query above the HNSW threshold reaches the load during a flip only
/// for a model whose float index is already cached, because the float index is
/// not built while a flip is open. So the model's float index is cached before
/// the flip by an L2 query, which the exact index answers and which loads no
/// graph. The model's serving-generation cache is warm from that build, so the
/// load inside the flip matches the persisted generation 0 topology and the
/// flip guard is the only thing between it and the install. Inside the flip
/// the hook runs a cosine query: no graph may be resident afterwards, and the
/// hits must be the exact top hits of the committed generation. After the
/// rollback the next query loads that persisted topology, so the refusal was
/// for the open flip and not for the rows.
///
/// Falsification: a load that does not compare the number of flips open at its
/// install installs the generation 0 graph inside the flip. Its twin for a
/// flip that opened and closed during the load is
/// `load_refuses_install_after_publish_flip_moved_epoch`, in
/// `src/vector_store/hnsw_install_guard_tests.rs`.
#[test]
fn load_refuses_install_while_publish_flip_open() {
    let models = ["shadow-model-load-1", "shadow-model-load-2"];
    let tested = models[0];
    // Above the HNSW threshold, so a cosine query takes the graph path.
    let count = HNSW_THRESHOLD as usize + 1;
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    // The serving rows of the tested model, for the independent ranking.
    let mut serving_rows: Vec<(String, Vec<f32>)> = Vec::new();
    {
        let builder = VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
            .expect("open builder");
        let mut rng = SplitMix64SW::new(300);
        for prefix in ["old", "new"] {
            if prefix == "new" {
                builder.begin_shadow_generation(&models).expect("begin");
            }
            for model in models {
                for i in 0..count {
                    let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
                    let id = format!("{prefix}-{model}-{i}");
                    builder.add_payload(&id, 0, &VectorPayload::from_f32(&floats), model, "v1", FILED_AT)
                        .expect("add");
                    if prefix == "old" && model == tested {
                        serving_rows.push((id, floats));
                    }
                }
            }
            if prefix == "old" {
                // Persist the serving generation's topology, which the load reads.
                builder.rebuild_hnsw_index(tested).expect("persist the serving graph");
            }
        }
    }

    let probe = serving_rows[0].1.clone();
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    assert!(store.hnsw_graph_row_count(tested).expect("graph rows") > 0, "setup: the topology must be persisted");
    // Cache the float index while no flip is open.
    store.find_nearest_float(&probe, tested, 4, FloatMetric::L2).expect("caching query");
    assert!(store.float_index_resident(tested), "setup: the L2 query must cache the float index");
    assert!(!store.hnsw_index_resident(tested), "setup: an L2 query loads no graph");

    // What the hook saw right after its query: the float index resident, a
    // graph resident, and the hits.
    type DuringFlip = (bool, bool, Vec<synapsekit::VectorMatch>);
    let during_flip: Arc<std::sync::Mutex<Option<DuringFlip>>> = Arc::new(std::sync::Mutex::new(None));
    {
        let weak = Arc::downgrade(&store);
        let during_flip = during_flip.clone();
        let probe = probe.clone();
        *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during publish");
            let hits = store.find_nearest_float(&probe, tested, 4, FloatMetric::Cosine).expect("query during flip");
            *during_flip.lock().unwrap() =
                Some((store.float_index_resident(tested), store.hnsw_index_resident(tested), hits));
        }));
    }
    armed.store(true, Ordering::Release);
    assert!(store.publish_shadow_generation(&models).is_err(), "the armed fault rolls the flip back");
    armed.store(false, Ordering::Release);

    let (float_resident, graph_resident, hits) =
        during_flip.lock().unwrap().take().expect("the hook ran inside the flip");
    assert!(float_resident,
        "the cached float index must survive into the flip, or the query never reaches the load");
    assert!(!graph_resident, "a load that reached its install inside the flip must not install its graph");
    assert_eq!(hits.iter().map(|h| h.item_id.clone()).collect::<Vec<_>>(), exact_cosine_top(&serving_rows, &probe, 4),
        "the exact index must answer inside the flip with the exact top hits; got {:?}", id_gens(&hits));
    assert!(hits.iter().all(|h| h.generation == 0), "inside the flip only generation 0 answers; got {:?}", id_gens(&hits));

    // After the rollback no flip overlaps, so the next query loads the persisted topology.
    let hits = store.find_nearest_float(&probe, tested, 4, FloatMetric::Cosine).expect("query after the rollback");
    assert!(store.hnsw_index_resident(tested), "after the rollback the load must install the persisted graph");
    assert_eq!(store.last_served_graph_generation(tested), Some(0),
        "the graph that answers must carry the serving generation");
    assert_eq!(store.hnsw_build_count_for(tested), 0, "the graph must come from a load, never a rebuild");
    assert_eq!(hits.first().map(|h| h.item_id.as_str()), Some(serving_rows[0].0.as_str()),
        "the probe's own row must be the top hit; got {:?}", id_gens(&hits));
}

/// A panic inside the flip's transaction block still closes the flip
/// window: afterwards the store caches again. The float index is the
/// observable cache: it is not kept while a flip is open.
///
/// Falsification: closing the window by hand after the block, rather than on
/// drop, leaves it open after the panic, and no float index is cached again.
#[test]
fn panic_inside_flip_closes_the_flip_window() {
    let (_scratch, db) = tmp_db();
    let (storage, armed) = open_fault_storage(&db);
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    const MODEL_B: &str = "shadow-model-b-panic";
    for model in [MODEL_A, MODEL_B] {
        store.add_payload(&format!("old-{model}"), 0, &VectorPayload::from_f32(&[0.1, 0.2, 0.3, 0.4]), model, "v1", FILED_AT)
            .expect("serving add");
    }
    store.begin_shadow_generation(&[MODEL_A, MODEL_B]).expect("begin");
    for model in [MODEL_A, MODEL_B] {
        store.add_payload(&format!("new-{model}"), 0, &VectorPayload::from_f32(&[0.4, 0.3, 0.2, 0.1]), model, "v1", FILED_AT)
            .expect("shadow add");
    }
    store.evict_float_indices();
    *storage.fault_row_store.hooks.on_fault.lock().unwrap() = Some(Box::new(|| panic!("panic inside the flip")));
    armed.store(true, Ordering::Release);
    let publish = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = store.publish_shadow_generation(&[MODEL_A, MODEL_B]);
    }));
    armed.store(false, Ordering::Release);
    assert!(publish.is_err(), "the hook's panic unwinds out of the publish");

    let hits = store.find_nearest_float(&[0.1, 0.2, 0.3, 0.4], MODEL_A, 2, FloatMetric::Cosine).unwrap();
    assert!(hits.iter().all(|h| h.generation == 0), "the rolled-back flip serves generation 0");
    assert!(store.float_index_resident(MODEL_A), "with the flip window closed the float index is cached again");
}
