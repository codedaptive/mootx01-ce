// RandomIndexingProvider.swift
//
// Random Indexing distributional-semantics embedding provider.
//
// Implements the *context-accumulation* (distributional) form of RI:
//   1. Each term gets a sparse ternary index vector in R^D.
//   2. A term's context vector is the sum of index vectors of
//      co-occurring terms within a sliding window over a corpus.
//   3. A document/query embedding is the pooled context vector of its
//      distinct terms: IDF-weighted sum, L2-normalised, corpus-mean
//      direction removed, L2-normalised (DistributionalPooling.swift).
//
// This is a GENUINE distributional method — "car" and "vehicle"
// share similar context vectors when they co-occur with the same
// neighbours ("drive", "road", "engine"). It captures co-occurrence
// meaning, not surface form, satisfying the dense lane's honesty requirement:
// the lane must not misreport what it computes.
//
// The provider conforms to SynapseKit.EmbeddingProvider:
//   embedFloat(_:)  → the D-dimensional pooled unit vector
//   embed(_:)       → FloatSimHash.project of that vector (Engram)
//
// Both operations are honest: `embedFloat` returns real RI coordinates,
// `embed` projects them to the 256-bit binary Engram through the
// substrate-canonical SimHash (per the EmbeddingProvider protocol's
// "providers that run a real computation override embedFloat" contract).
//
// ## Constants (documented, cross-port identical)
//
//   D        = 2048   Dimensionality of index/context vectors.
//   K        = 10     Nonzero positions per index vector (sparse ternary).
//   WINDOW   = 4      Co-occurrence window radius (±4 terms).
//
// Index vector generation: riIndexVector.swift.
// ## Lifecycle
//
//   train(terms:)  — accumulate context vectors AND the per-term document
//                    frequency (one call = one document).
//   finalize()     — fit the IDF table and the corpus-mean direction from
//                    the accumulated counts. Required before embedding.
//   embed / embedFloat / embedPair — pool through the fitted basis.
//
// ## Projection seed
//
//   RI_PROJECTION_SEED = 0x5249_5F56_315F_4D58  ("RI_V1_MX")
//   Model ID = "random-indexing-v1",  version = "1.1.0"

import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
// SubstrateKernel: FloatVecOps.l2Normalize is the canonical scalar
// float-vector normalisation. Using the substrate primitive guarantees
// bit-identity with the Rust port and with all other providers that
// need L2 normalisation.
import SubstrateKernel
import SynapseKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated primitives listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, float-vector ops (L2 norm,
// L2 normalise, dot, cosine), or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
import SubstrateML

// MARK: - RandomIndexingProvider

/// Random Indexing distributional-semantics embedding provider.
///
/// An instance holds a trained vocabulary map (term → context vector) plus
/// the pooling fit derived from it: the per-term IDF table and the unit
/// corpus-mean direction. The vocabulary is built by calling
/// `train(terms:window:)` once per document; `finalize()` then fits the
/// pooling state. An unfinalized provider returns the empty vector / `.zero`
/// for any text (no basis), and a finalized provider returns them for text
/// whose every term is OOV (the explicit no-context signal, surfaced as a
/// vocabulary miss on the float lane).
///
/// ## Thread safety
///
/// `RandomIndexingProvider` is `Sendable`. The vocab table and the pooling
/// fit are built during training/finalize and then read-only during
/// inference. Training is not concurrency-safe; callers must finish all
/// `train` calls and the `finalize()` before concurrent `embed` calls.
///
/// ## Conformance
///
/// Conforms to `SynapseKit.EmbeddingProvider`. modelID = "random-indexing-v1",
/// modelVersion = "1.1.0". Projection seed = `riProjectionSeed`.
public final class RandomIndexingProvider: EmbeddingProvider, @unchecked Sendable {

    // MARK: Properties

    public let modelID: String
    public let modelVersion: String

    /// The model identity fixes the basis dimension across training, persistence,
    /// and reads. Unrelated legacy RI identities retain the original dimension.
    public var dimensions: Int { RIRepresentation.resolve(modelID: modelID)?.dimensions ?? riDimension }

    /// FloatSimHash projection seed. Fixed to riProjectionSeed; stored
    /// for cross-provider seed isolation per spec I-4.
    let projectionSeed: UInt64

    /// Trained context vectors, keyed by lowercased term.
    /// Read-only after training is complete.
    var vocab: [String: [Float]]

    /// Document frequency and document count accumulated by `train`, one
    /// document per call. The IDF table and the corpus-mean direction are
    /// derived from this at `finalize()`; it is training-phase state and is
    /// persisted in the counts blob, never in the basis blob.
    var counts: TermDocumentCounts

    /// Smoothed IDF per vocabulary term, fitted at `finalize()`. Applied to
    /// documents and queries alike by `DistributionalPooling.pool`.
    var idfTable: [String: Float]

    /// Unit corpus-mean direction fitted at `finalize()` (D long), or empty
    /// when no term contributed. Removed from every pooled vector.
    var meanDirection: [Float]

    /// True once `finalize()` has fitted the pooling state for the current
    /// vocabulary; cleared by every `train` call. Embedding an unfinalized
    /// provider yields the no-basis signal rather than an unweighted sum.
    var isFinalized: Bool

    // MARK: Initialiser

    public init(
        modelID: String = "random-indexing-v1",
        modelVersion: String = "1.1.0",
        projectionSeed: UInt64 = riProjectionSeed
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.projectionSeed = projectionSeed
        self.vocab = [:]
        self.counts = TermDocumentCounts()
        self.idfTable = [:]
        self.meanDirection = []
        self.isFinalized = false
    }
}
