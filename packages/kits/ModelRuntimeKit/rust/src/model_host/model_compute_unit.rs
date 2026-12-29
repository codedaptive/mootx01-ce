use serde::{Deserialize, Serialize};

/// A compute unit a hosted model runs on, in ladder order; the serde names are
/// the wire's spelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ModelComputeUnit {
    #[serde(rename = "neural-engine")]
    NeuralEngine,
    #[serde(rename = "gpu")]
    Gpu,
    #[serde(rename = "cpu")]
    Cpu,
}
