//! The compute unit a placement report prints, in the wire vocabulary.

use corpus_kit::encoder::PlacementUnit;

/// The compute unit, in the wire vocabulary the report prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderPlacementUnit {
    /// Loaded on the Neural Engine.
    NeuralEngine,
    /// Loaded on the GPU.
    Gpu,
    /// Loaded on the CPU, or a seam with no report.
    Cpu,
    /// Not resident: checked and idle (no reason), lane off, or a failed load
    /// awaiting its retry (the reason says which).
    NotLoaded,
}

impl EncoderPlacementUnit {
    /// The wire value: `neural-engine`, `gpu`, `cpu` or `not-loaded`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NeuralEngine => "neural-engine",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
            Self::NotLoaded => "not-loaded",
        }
    }
}

impl From<PlacementUnit> for EncoderPlacementUnit {
    /// The report unit of a compute unit.
    fn from(unit: PlacementUnit) -> Self {
        match unit {
            PlacementUnit::NeuralEngine => Self::NeuralEngine,
            PlacementUnit::Gpu => Self::Gpu,
            PlacementUnit::Cpu => Self::Cpu,
        }
    }
}
