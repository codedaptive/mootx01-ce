//! SynapseKit error surface. Cases are shared with the conformance fixtures
//! so conformance tests can reuse them.

mod is_shadow_mutation_busy;

/// Structured errors for SynapseKit operations.
#[derive(Debug, PartialEq)]
pub enum SynapseKitError {
    /// Embedding inference failed. Payload is the underlying reason
    /// (e.g. ONNX runtime error). Surfaced by
    /// `EmbeddingProvider::embed`.
    EmbeddingFailed(String),

    /// Model not loaded or not available on this platform. Payload
    /// names the model that was requested.
    ModelUnavailable(String),

    StoreUnavailable(String),

    SchemaStoreFailed(persistence_kit::StorageError),

    /// A `VectorPayload` was constructed with an inconsistent or
    /// unsupported kind/dim/bytes combination. Payload describes the
    /// violation.
    InvalidPayload(String),

    /// A write carried a float that is NaN or infinite: a Float32 or
    /// Container element, an Int8 or span dequantisation scale, or a raw
    /// float vector handed to a write (container coefficients, an RI
    /// representation). Only finite floats are stored, so the raw-distance
    /// encoding (SYNAPSEKIT_SPEC B-13f) never sees NaN. Returned before any
    /// row is written; in a batch, one such vector refuses the whole batch.
    /// Payload names the write and the offending element.
    NonFiniteVector(String),

    /// `VectorStore::shared_for` was asked for the store of a storage that
    /// already has one, with a sidecar path different from the one the store
    /// was opened with. One storage has one store, and a store has one
    /// sidecar, so the second opener is refused rather than handed a store
    /// configured differently from what it asked for. Payload names both
    /// sidecar paths.
    StoreConfigurationMismatch(String),

    /// Raw bytes in the store could not be decoded into a valid typed
    /// vector. Payload describes the failure.
    DecodingFailure(String),

    /// Trained distributional provider's `embed_float` returned no vector
    /// because all query tokens are out-of-vocabulary (OOV). The provider
    /// HAS a trained basis (vocab is non-empty) but none of the query's
    /// tokens appear in it.
    ///
    /// Distinct from `EmbeddingFailed` (structural opt-out — provider
    /// structurally cannot produce float vectors). Thrown by RI, PPMI, LSA,
    /// NMF providers when vocab is non-empty but zero query tokens match.
    ///
    /// The corpus layer catches this and maps it to
    /// `FloatLaneOutcome::UnavailableNoVocabHit`. Payload describes which
    /// provider threw and how many tokens were OOV.
    EmbedFloatVocabMiss(String),
}
