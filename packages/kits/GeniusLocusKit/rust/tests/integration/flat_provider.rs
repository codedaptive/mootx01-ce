// Test support: the zero-vector embedding provider the lexical-lane tests
// share, so the lexical lane is the signal under test.

use engram_lib::Engram;
use synapsekit::{EmbeddingProvider, SynapseKitError};

/// Zero-vector provider: the lexical lane is the signal under test.
pub struct FlatProvider;
impl EmbeddingProvider for FlatProvider {
    fn model_id(&self) -> &str { "flat-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, SynapseKitError> { Ok(vec![0.0; 384]) }
}
