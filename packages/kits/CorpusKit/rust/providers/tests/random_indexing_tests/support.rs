//! The shared canonical fixture and its file model.

use serde::Deserialize;

// Embed the shared canonical file at compile time, three directories up
// from rust-providers/tests/random_indexing_tests/.
const FIXTURE: &[u8] =
    include_bytes!("../../../../Tests/SharedVectors/ri_canonical_vectors.json");

// MARK: - Canonical file model

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct IndexVectorEntry {
    pub(super) term: String,
    pub(super) nonzero_positions: Vec<usize>,
    pub(super) signs: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ContextVectorEntry {
    pub(super) term: String,
    pub(super) float_bits: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DocumentEmbeddingEntry {
    pub(super) text: String,
    pub(super) block0: u64,
    pub(super) block1: u64,
    pub(super) block2: u64,
    pub(super) block3: u64,
    pub(super) float_bits: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CanonicalFile {
    pub(super) ri_d: usize,
    pub(super) ri_k: usize,
    pub(super) ri_w: usize,
    pub(super) projection_seed: u64,
    pub(super) corpus: Vec<Vec<String>>,
    pub(super) index_vectors: Vec<IndexVectorEntry>,
    pub(super) context_vectors: Vec<ContextVectorEntry>,
    pub(super) document_embeddings: Vec<DocumentEmbeddingEntry>,
}

// MARK: - Load the fixture once (lazy initialization)

pub(super) fn load_fixture() -> CanonicalFile {
    serde_json::from_slice(FIXTURE).expect("ri_canonical_vectors.json must be valid JSON")
}
