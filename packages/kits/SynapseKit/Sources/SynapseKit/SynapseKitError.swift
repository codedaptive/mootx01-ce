import Foundation
import PersistenceKit

/// Structured errors for SynapseKit operations. Per MOOTx01 standard,
/// errors are concrete enum cases — never optionals plus logging.
public enum SynapseKitError: Error, Sendable, Equatable {
    /// Embedding inference failed. Associated value is the underlying
    /// reason (e.g. the host inference closure's error description). Surfaced by
    /// `EmbeddingProvider.embed(_:)`.
    case embeddingFailed(String)

    /// Model not loaded or not available on this platform. Associated
    /// value names the model that was requested.
    case modelUnavailable(String)

    case storeUnavailable(String)
    case schemaStoreFailed(StorageError)

    /// A VectorPayload is structurally invalid — wrong kind, wrong byte
    /// count, or inconsistent dim/bytes. Associated value describes the
    /// inconsistency. Thrown by VectorPayload.asEngram() and
    /// VectorPayload.asFloats().
    case invalidPayload(String)

    /// A write carried a float that is NaN or infinite: a float32 or
    /// container element, an int8 or span dequantisation scale, or a raw
    /// float vector handed to a write (container coefficients, an RI
    /// representation). Only finite floats are stored, so the raw-distance
    /// encoding (SYNAPSEKIT_SPEC B-13f) never sees NaN. Thrown before any
    /// row is written; in a batch, one such vector refuses the whole batch.
    /// Associated value names the write and the offending element.
    case nonFiniteVector(String)

    /// `VectorStore.shared(for:sidecarURL:)` was asked for the store of a
    /// storage that already has one, with a sidecar URL different from the
    /// one the store was opened with. One storage has one store, and a store
    /// has one sidecar, so the second opener is refused rather than handed a
    /// store configured differently from what it asked for. Associated value
    /// names both sidecar URLs.
    case storeConfigurationMismatch(String)

    /// A VectorRecordKey, row, or schema element is malformed in a way
    /// that prevents decode. Associated value describes the malformation.
    case decodingFailure(String)

    /// A trained distributional provider's `embedFloat` returned no vector
    /// because all query tokens are out-of-vocabulary (OOV) — the provider
    /// HAS a trained basis but the query's vocabulary does not intersect it.
    ///
    /// This is distinct from `embeddingFailed` (structural opt-out: the
    /// provider has no float lane at all). Thrown by distributional providers
    /// (RandomIndexing, PPMI, LSA, NMF) when their vocab is non-empty but
    /// no query token hits. `Corpus.floatNearest` catches this and maps it
    /// to `FloatLaneOutcome.unavailableNoVocabHit` so callers observe the
    /// correct dark-lane reason.
    ///
    /// - Parameter description: Human-readable detail (e.g. "vocab size N,
    ///   but 0 of M query tokens matched").
    case embedFloatVocabMiss(String)
}
