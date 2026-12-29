// hybrid_recall/recall_frame_tuning_impl.rs
//
// Inherent impl of `RecallFrameTuning`.

use super::RecallFrameTuning;

impl RecallFrameTuning {
    /// Default tuning.
    pub const fn default_tuning() -> Self {
        Self {
            bm25_weight: 0.3,
            vector_weight: 0.7,
            rrf_k: 60,
            mmr_lambda: 0.7,
            page_size: 50,
            chest_diversity: false,
        }
    }
}
