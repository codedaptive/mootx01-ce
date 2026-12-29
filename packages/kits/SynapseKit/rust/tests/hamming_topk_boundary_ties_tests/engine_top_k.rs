// codechi:test rit
//! BruteForceIndex, MIHIndex and VectorStore::find_nearest return the expected
//! ordered top-K.

use super::*;

/// BruteForceIndex — the oracle — returns exactly the expected lists.
#[test]
fn brute_force_index_returns_expected_ordered_top_k() {
    let f = load_fixture();
    let mut index = BruteForceIndex::new();
    for c in &f.candidates {
        index.add(record_key(&c.item_id, &f), VectorPayload::from_engram(&c.engram)).expect("add");
    }
    for c in &f.cases {
        let hits = index
            .search(&VectorPayload::from_engram(&f.probe), DenseMetric::HAMMING, c.k, None)
            .expect("search");
        let got: Vec<(String, i32)> = hits.iter().map(|h| (h.key.item_id.clone(), h.raw_distance)).collect();
        assert_ordered_list(&got, &c.expected, &format!("BruteForceIndex k={}", c.k));
    }
}

/// MIHIndex at m=16 (the production band count) and m=4 returns the same
/// lists as the oracle — the progressive-radius heap must keep the
/// (distance, vec_hash, key) order at the K-th boundary.
#[test]
fn mih_index_returns_expected_ordered_top_k() {
    let f = load_fixture();
    for band_count in [MIHBandCount::M16, MIHBandCount::M4] {
        let mut index = MIHIndex::new(band_count);
        for c in &f.candidates {
            index.add(record_key(&c.item_id, &f), VectorPayload::from_engram(&c.engram)).expect("add");
        }
        for c in &f.cases {
            let hits = index
                .search(&VectorPayload::from_engram(&f.probe), DenseMetric::HAMMING, c.k, None)
                .expect("search");
            let got: Vec<(String, i32)> = hits.iter().map(|h| (h.key.item_id.clone(), h.raw_distance)).collect();
            assert_ordered_list(&got, &c.expected, &format!("MIHIndex m={} k={}", band_count as u32, c.k));
        }
    }
}

/// VectorStore::find_nearest on both index tiers: the brute-force tier
/// (threshold above the corpus size) and the MIH tier (mih_threshold = 1
/// promotes to MIH as soon as one live binary vector exists). Both must serve
/// exactly the expected lists through the public seam.
#[test]
fn vector_store_find_nearest_returns_expected_ordered_top_k() {
    let f = load_fixture();
    for mih_threshold in [1_000_000u32, 1u32] {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        storage.open(&VectorStore::schema_declaration()).expect("open schema");
        let store = VectorStore::new_with_threshold(storage, None, mih_threshold, MIHBandCount::M16);
        for c in &f.candidates {
            store
                .add_payload(&c.item_id, 0, &VectorPayload::from_engram(&c.engram),
                             &f.model_id, &f.model_version, 1_700_000_000)
                .expect("add_payload");
        }
        for c in &f.cases {
            let matches = store.find_nearest(&f.probe, &f.model_id, c.k).expect("find_nearest");
            let got: Vec<(String, i32)> = matches.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
            assert_ordered_list(&got, &c.expected,
                                &format!("VectorStore(mih_threshold={mih_threshold}) k={}", c.k));
        }
    }
}
