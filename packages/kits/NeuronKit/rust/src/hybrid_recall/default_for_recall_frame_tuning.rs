// hybrid_recall/default_for_recall_frame_tuning.rs
//
// `Default` for `RecallFrameTuning`.

use super::RecallFrameTuning;

impl Default for RecallFrameTuning {
    fn default() -> Self {
        Self::default_tuning()
    }
}
