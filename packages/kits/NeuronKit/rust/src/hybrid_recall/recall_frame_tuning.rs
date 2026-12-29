// hybrid_recall/recall_frame_tuning.rs
//
// The `RecallFrameTuning` struct.

use serde::{Deserialize, Serialize};

/// Tuning knobs. Defaults per NEURONKIT_INTERFACE `RecallFrameTuning`:
/// `bm25_weight = 0.3`, `vector_weight = 0.7`, `rrf_k = 60`,
/// `mmr_lambda = 0.7`, `page_size = 50`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecallFrameTuning {
    pub bm25_weight: f32,
    pub vector_weight: f32,
    pub rrf_k: i32,
    pub mmr_lambda: f32,
    pub page_size: i32,
    /// ADR-027 D3: when true, two candidates in the same container score
    /// 1.0 in the MMR similarity before any shingle compare. `hybrid_recall`
    /// turns it on when the estate preference `chest_recall_diversity` reads
    /// on; a caller sets it to force it, which also skips that read. Absent
    /// from a stored tuning row (`serde(default)`), so older `recall_tuning`
    /// manifests still decode.
    #[serde(default)]
    pub chest_diversity: bool,
}
