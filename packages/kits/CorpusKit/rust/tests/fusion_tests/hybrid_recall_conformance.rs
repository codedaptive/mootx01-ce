// codechi:test rit
use super::*;

// ─── HybridRecall conformance ─────────────────────────────────────────────────
//
// Pin the documented RRF formula for the standard two-lane config
// (vector_weight=0.6, keyword_weight=0.4, rrf_k=60):
//
//   item-A: vector rank 1, keyword rank 2 → fused = 0.6/61 + 0.4/62
//   item-B: vector rank 2, keyword rank 1 → fused = 0.6/62 + 0.4/61
//   item-C: vector rank 3 only            → fused = 0.6/63
//
// Expected order: item-A > item-B > item-C.
// (0.6*62 + 0.4*61) / (61*62) vs (0.6*61 + 0.4*62) / (61*62)
// numerators: 37.2+24.4=61.6 vs 36.6+24.8=61.4 → A > B, not a tie.

#[test]
fn hybrid_recall_rrf_formula_conformance() {
    let rrf_k: f32 = 60.0;
    let vw: f32 = 0.6;
    let kw: f32 = 0.4;

    let score_a = vw / (rrf_k + 1.0) + kw / (rrf_k + 2.0);
    let score_b = vw / (rrf_k + 2.0) + kw / (rrf_k + 1.0);
    let score_c = vw / (rrf_k + 3.0);

    let mut ranked: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    ranked.insert(
        LaneTag::BinaryDense,
        vec![
            ("item-A".to_string(), 1),
            ("item-B".to_string(), 2),
            ("item-C".to_string(), 3),
        ],
    );
    ranked.insert(
        LaneTag::Sparse,
        vec![
            ("item-B".to_string(), 1),
            ("item-A".to_string(), 2),
        ],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::BinaryDense, vw);
        m.insert(LaneTag::Sparse, kw);
        m
    };
    let hits = fuse(&ranked, None, &weights, rrf_k);
    assert_eq!(hits.len(), 3);

    let eps = 1e-5_f32;
    let hit_a = hits.iter().find(|h| h.item_id == "item-A").unwrap();
    let hit_b = hits.iter().find(|h| h.item_id == "item-B").unwrap();
    let hit_c = hits.iter().find(|h| h.item_id == "item-C").unwrap();

    assert!((hit_a.fused_score - score_a).abs() < eps, "item-A formula");
    assert!((hit_b.fused_score - score_b).abs() < eps, "item-B formula");
    assert!((hit_c.fused_score - score_c).abs() < eps, "item-C formula");

    // Order: item-A > item-B > item-C.
    assert_eq!(hits[0].item_id, "item-A");
    assert_eq!(hits[1].item_id, "item-B");
    assert_eq!(hits[2].item_id, "item-C");
}

// ─── HybridRecall end-to-end conformance (InMemory) ──────────────────────────
//
// Runs HybridRecall.recall end-to-end and verifies:
//   - three chunks, "alpha document" has best vector proximity AND best
//     keyword match for query "alpha" → it must rank first.
//   - results are score descending.
//   - top result has a non-nil vector_score (it contributed a vector hit).
//
// Uses the `InMemoryStorage` backend (`InMemoryStorage::with_estate`). The shared
// lock keeps the exclusive telemetry tests from counting its emissions.

#[test]
fn hybrid_recall_conformance_end_to_end() {
    let _guard = shared_lock();

    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = VectorStore::open_shared(vector_storage).expect("vector store");
    let bundle_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let bundle_store = BundleStore::open(bundle_storage).expect("bundle store");

    let texts = ["alpha document", "beta document", "gamma document"];
    let mut chunks: Vec<Chunk> = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let hlc = HLC {
            physical_time: i as i64,
            logical_count: 0,
            node_id: 1,
        };
        chunks.push(Chunk::new(
            Uuid::new_v4(),
            "src-1",
            i * 100,
            text.len(),
            *text,
            hlc,
            BTreeMap::new(),
        ));
    }
    bundle_store.insert(&chunks, 1_000_000).expect("insert chunks");

    // Index keyword lane via InvertedIndexStore (SQLite-backed, in-memory for tests).
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    for chunk in &chunks {
        let tokens = default_keyword_tokens(chunk.text.as_str());
        inverted_index.index(&chunk.id.to_string(), &tokens).expect("index chunk");
    }

    // Probe is all-zeros; Hamming distances are popcount(engram) = 1, 2, 3.
    let engrams = [
        Engram::new(0x1, 0, 0, 0),
        Engram::new(0x3, 0, 0, 0),
        Engram::new(0x7, 0, 0, 0),
    ];
    for (chunk, eng) in chunks.iter().zip(engrams.iter()) {
        vector_store
            .add_vector(&chunk.id.to_string(), eng, "test-model", "1.0", 0)
            .expect("add_vector");
    }
    let probe = Engram::new(0, 0, 0, 0);

    let results = recall(
        &probe,
        "alpha",
        "test-model",
        3,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall");

    assert_eq!(results.len(), 3, "all three chunks returned");
    assert_eq!(
        results[0].chunk.text, "alpha document",
        "alpha document ranks first (best vector proximity + keyword match)"
    );
    // Results are score descending.
    assert!(results[0].score >= results[1].score);
    assert!(results[1].score >= results[2].score);
    // Top result should expose a non-None vector_score.
    assert!(results[0].vector_score.is_some(), "vector_score non-nil for top result");
}
