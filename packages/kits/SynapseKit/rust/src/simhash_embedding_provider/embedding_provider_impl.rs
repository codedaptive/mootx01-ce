//! `FloatSimHashEmbeddingProvider`: its `EmbeddingProvider` conformance. A
//! child module so it reads the provider's private fields.

use engram_lib::Engram;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_ml::float_simhash;

use crate::{EmbeddingProvider, SynapseKitError};

use super::FloatSimHashEmbeddingProvider;

impl EmbeddingProvider for FloatSimHashEmbeddingProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn model_version(&self) -> &str {
        &self.model_version
    }

    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        // Empty-input contract from the EmbeddingProvider trait:
        // every conformer returns the substrate's canonical zero
        // engram for the empty string. Short-circuit before
        // touching the inference closure so the contract holds
        // even when callers pass closures that would otherwise
        // hash empty input to a non-zero vector.
        if text.is_empty() {
            return Ok(Engram::ZERO);
        }
        let floats = (self.inference)(text).map_err(SynapseKitError::EmbeddingFailed)?;
        // `float_simhash::project` returns a `Fingerprint256`;
        // `Engram` is a type alias for `Fingerprint256` in the
        // EngramLib crate. The substrate's canonical projection
        // IS the engram -- no reconstruction needed.
        Ok(float_simhash::project(&floats, self.projection_seed))
    }

    /// Return the dense float vector from the inference closure — the float
    /// lane source. A caller that needs both lanes calls `embed_pair`, which
    /// runs the closure once. Empty input returns `vec![]`.
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        (self.inference)(text).map_err(SynapseKitError::EmbeddingFailed)
    }

    /// Return the binary engram and the dense float vector from ONE call of
    /// the inference closure: the vector is projected for the engram and
    /// returned as the float lane. The result equals `(embed(text),
    /// embed_float(text))`; the trait's default would call the closure for
    /// each. Empty input returns `(Engram::ZERO, vec![])` without calling it.
    /// An inference error surfaces as `EmbeddingFailed`, as from `embed`.
    fn embed_pair(&self, text: &str) -> Result<(Engram, Vec<f32>), SynapseKitError> {
        if text.is_empty() {
            return Ok((Engram::ZERO, Vec::new()));
        }
        let floats = (self.inference)(text).map_err(SynapseKitError::EmbeddingFailed)?;
        Ok((float_simhash::project(&floats, self.projection_seed), floats))
    }
}
