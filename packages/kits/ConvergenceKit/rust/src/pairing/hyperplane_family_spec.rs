use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HyperplaneFamilySpec {
    pub seed: u64,
    pub dimension: u32,
}

impl HyperplaneFamilySpec {
    pub fn new(seed: u64) -> Self {
        HyperplaneFamilySpec { seed, dimension: 256 }
    }

    pub fn with_dimension(seed: u64, dimension: u32) -> Self {
        HyperplaneFamilySpec { seed, dimension }
    }
}
