//! The compute unit a fact-chain model prefers: the kit's configuration
//! surface (the Tiny's `fact_extraction.extractor_unit`). The loads walk
//! ModelRuntimeKit's compute ladder, which records their placements
//! (FACTEXTRACTIONKIT_SPEC § The compute ladder); the providers map this unit
//! to ModelRuntimeKit's own. The spelling is the encoders'
//! (`corpus_kit::encoder::PlacementUnit`), so a status reader sees one.
//! Swift twin: `FactComputeUnit.swift`.

use serde::{Deserialize, Serialize};

/// A compute unit a fact-chain model load asks for, in ladder order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FactComputeUnit {
    /// The Neural Engine preferred.
    #[serde(rename = "neural-engine")]
    NeuralEngine,
    /// The GPU preferred.
    #[serde(rename = "gpu")]
    Gpu,
    /// The CPU only, the last rung.
    #[serde(rename = "cpu")]
    Cpu,
}

impl FactComputeUnit {
    /// Every unit, in ladder order.
    pub const ALL: [FactComputeUnit; 3] = [Self::NeuralEngine, Self::Gpu, Self::Cpu];

    /// The status and wire spelling: `neural-engine`, `gpu`, `cpu`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NeuralEngine => "neural-engine",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }

    /// The unit `name` spells (`as_str`); none for any other text.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_str() == name)
    }
}

#[cfg(test)]
mod tests;
