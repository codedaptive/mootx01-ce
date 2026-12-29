// placement_unit.rs: `PlacementUnit`, the compute unit an encoder was loaded for.

/// The compute unit an encoder was loaded for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacementUnit {
    /// The Neural Engine (Core ML provider with `CPUAndNeuralEngine`).
    NeuralEngine,
    /// A GPU provider.
    Gpu,
    /// The CPU provider alone.
    Cpu,
}

impl PlacementUnit {
    /// The serve-line and status vocabulary.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NeuralEngine => "neural-engine",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }
}
