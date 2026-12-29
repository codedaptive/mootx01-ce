use serde::{Deserialize, Serialize};

/// The frames a stack sample of the bench's process caught; filled by the executable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelBenchStackSample {
    /// Lines naming Neural Engine frames.
    pub neural_engine_frames: usize,
    /// Lines naming GPU frames.
    pub gpu_frames: usize,
}
