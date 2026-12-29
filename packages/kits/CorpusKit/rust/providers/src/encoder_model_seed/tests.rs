// codechi:test zut
use super::*;

#[test]
fn seed_matches_checked_in_manifests() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let manifest_names = [
        "encoder-models-arctic-v2-apple.json",
        "encoder-models-onnx.json",
    ];

    for name in &manifest_names {
        let path = std::path::Path::new(manifest_dir)
            .join("../../../../../tools/encoder-models")
            .join(name);
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
        let manifest: serde_json::Value = serde_json::from_str(&raw)
            .unwrap_or_else(|e| panic!("failed to parse {}: {}", name, e));

        assert_eq!(
            manifest["model_id"].as_str().unwrap(),
            EncoderModelSeed::MODEL_ID,
            "{name}: model_id mismatch"
        );
        assert_eq!(
            manifest["model_version"].as_str().unwrap(),
            EncoderModelSeed::MODEL_VERSION,
            "{name}: model_version mismatch"
        );
        assert_eq!(
            manifest["dim"].as_u64().unwrap(),
            EncoderModelSeed::DIM as u64,
            "{name}: dim mismatch"
        );
        assert_eq!(
            manifest["query_prefix"].as_str().unwrap(),
            EncoderModelSeed::QUERY_PREFIX,
            "{name}: query_prefix mismatch"
        );
        assert_eq!(
            manifest["doc_prefix"].as_str().unwrap(),
            EncoderModelSeed::DOC_PREFIX,
            "{name}: doc_prefix mismatch"
        );
        assert_eq!(
            manifest["pooling"].as_str().unwrap(),
            EncoderModelSeed::POOLING,
            "{name}: pooling mismatch"
        );
        assert_eq!(
            manifest["tokenizer_hash"].as_str().unwrap(),
            EncoderModelSeed::TOKENIZER_HASH,
            "{name}: tokenizer_hash mismatch"
        );
        assert_eq!(
            manifest["window_words"].as_u64().unwrap(),
            EncoderModelSeed::WINDOW_WORDS as u64,
            "{name}: window_words mismatch"
        );
        assert_eq!(
            manifest["overlap_divisor"].as_u64().unwrap(),
            EncoderModelSeed::OVERLAP_DIVISOR as u64,
            "{name}: overlap_divisor mismatch"
        );
        assert_eq!(
            manifest["max_spans"].as_u64().unwrap(),
            EncoderModelSeed::MAX_SPANS as u64,
            "{name}: max_spans mismatch"
        );
        assert_eq!(
            manifest["max_sequence"].as_u64().unwrap(),
            EncoderModelSeed::MAX_SEQUENCE as u64,
            "{name}: max_sequence mismatch"
        );
    }
}
