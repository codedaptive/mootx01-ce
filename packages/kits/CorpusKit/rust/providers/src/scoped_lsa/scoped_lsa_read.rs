//! `ScopedLsaRead`.

use synapsekit::VectorMatch;

pub struct ScopedLsaRead {
    pub generation: String,
    pub model_id: String,
    pub dimensions: usize,
    pub matches: Vec<VectorMatch>,
}
