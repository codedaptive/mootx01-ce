//! The shared chunk-HLC backfill vectors, read from the Swift package's fixture file.

use corpus_kit::BundleStore;
use substrate_types::hlc::HLC;

#[test]
fn chunk_hlc_backfill_matches_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_slice(&std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"), "/../Tests/SharedVectors/chunk_hlc_backfill_vectors_v1.json"
    )).unwrap()).unwrap();
    assert_eq!(fixture["format"].as_str(), Some("chunk_hlc_backfill_vectors_v1"));
    let vectors = fixture["vectors"].as_array().unwrap();
    assert!(!vectors.is_empty());
    for vector in vectors {
        let packed = vector["packed"].as_str().unwrap().parse::<u64>().unwrap();
        assert_eq!(vector["packed_i64"].as_i64().unwrap() as u64, packed, "{}", vector["name"]);
        let expected = HLC::new(
            vector["physical_time"].as_i64().unwrap(),
            i32::try_from(vector["logical_count"].as_i64().unwrap()).unwrap(),
            i32::try_from(vector["node_id"].as_i64().unwrap()).unwrap(),
        );
        assert_eq!(BundleStore::derive_chunk_hlc(
            packed, vector["created_at_ms"].as_i64().unwrap(), vector["now_ms"].as_i64().unwrap(),
        ), expected, "{}", vector["name"]);
    }
    assert_eq!(BundleStore::derive_chunk_hlc(0, i64::MAX, i64::MAX), HLC::new(i64::MAX, 0, 0));
    assert_eq!(BundleStore::derive_chunk_hlc(1, i64::MIN, i64::MIN), HLC::new(i64::MIN, 0, 0));
}
