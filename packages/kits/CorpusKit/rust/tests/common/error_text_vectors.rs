//! Loads the shared CorpusKitError description table
//! (`Tests/SharedVectors/corpus_kit_error_text_vectors.json`) that both ports test against.

use serde_json::Value;

pub fn load_error_text_vectors() -> Vec<Value> {
    serde_json::from_slice(include_bytes!(
        "../../../Tests/SharedVectors/corpus_kit_error_text_vectors.json"
    ))
    .unwrap()
}
