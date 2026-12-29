//! Vector and bed loading, and the row shapes the scanner conformance tests read.

use serde::{
    de::DeserializeOwned,
    Deserialize,
};
use serde_json::Value;
use std::{path::PathBuf, sync::OnceLock};

// ---------------------------------------------------------------------------
// Vector loading
// ---------------------------------------------------------------------------

/// Deserializes only the scanner-vector fields requested by a test.
fn load_scanner_vectors<T: DeserializeOwned>() -> T {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors/scanner-vectors-v22.json");
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Cannot read scanner-vectors-v22.json: {}", e));
    serde_json::from_str(&content).expect("scanner-vectors-v22.json is not valid JSON")
}

/// Shares the full scanner vectors within a test process.
pub(super) fn scanner_vectors() -> &'static Value {
    static VECTORS: OnceLock<Value> = OnceLock::new();
    VECTORS.get_or_init(load_scanner_vectors)
}

/// Deserializes the nonblank lines of one bed in source order.
pub(super) fn bed_rows<T: DeserializeOwned>(bed: &str) -> Vec<T> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors")
        .join(format!("{}-intent-span-v22.jsonl", bed));
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Cannot read {}: {}", path.display(), e));
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(i, line)| {
            serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("bed={} row={} bad JSON: {}", bed, i, e))
        })
        .collect()
}

/// Retains the source text and row identity needed by scanner comparisons.
#[derive(Deserialize)]
pub(super) struct ScannerBedRow {
    pub(super) drawer_id: Option<String>,
    pub(super) original: String,
}

/// Retains only the scanner-vector rows needed for enrichment comparisons.
#[derive(Deserialize)]
pub(super) struct SplitEnrichmentVectors {
    pub(super) rows: Vec<SplitEnrichmentVectorRow>,
}

/// Identifies an enrichment oracle row and its expected split.
#[derive(Deserialize)]
pub(super) struct SplitEnrichmentVectorRow {
    pub(super) drawer_id: Option<String>,
    pub(super) split_enrichment: SplitEnrichmentExpected,
}

/// Holds the oracle's expected body and trailer.
#[derive(Deserialize)]
pub(super) struct SplitEnrichmentExpected {
    pub(super) body: String,
    pub(super) trailer: String,
}

/// Retains the bed text needed to construct an enrichment input.
#[derive(Deserialize)]
pub(super) struct SplitEnrichmentBedRow {
    pub(super) original: String,
    pub(super) enrichment_trailer: Option<String>,
}

/// Retains the bed fields checked by the digest and token test.
#[derive(Deserialize)]
pub(super) struct DigestBedRow {
    pub(super) original: String,
    pub(super) drawer_id: Option<String>,
    pub(super) source_sha256: String,
    pub(super) metrics: DigestMetrics,
    pub(super) enrichment_trailer: Option<String>,
}

/// Holds the oracle's original-text token estimate.
#[derive(Deserialize)]
pub(super) struct DigestMetrics {
    pub(super) original_tokens_est: u64,
}
