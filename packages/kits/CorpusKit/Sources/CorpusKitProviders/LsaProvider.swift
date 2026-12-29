// LsaProvider.swift — Latent Semantic Analysis embedding provider.
// Wing-scoped LSA bases are maintained through GLK (see ScopedLSAIndex);
// the estate default ensemble is Random Indexing only.
//
// Latent Semantic Analysis (LSA / LSI) distributional-semantics
// embedding provider.
//
// ## Algorithm
//
//   1. Build a term-document matrix M (documents × terms) with
//      TF-IDF weighting (term frequency scaled by inverse document
//      frequency log((N+1)/(df+1)), clamped to >= 0).
//      CANONICAL tokenizer: CorpusKit.defaultKeywordTokens.
//
//   2. Run JacobiSVD.decompose on M (documents × terms), transposing
//      only for the wide-matrix case:
//        M ≈ U · diag(Σ) · Vᵀ
//      where U is documents × k, Σ is k×k, Vᵀ is k × terms.
//
//   3. Document embedding (for document d trained in the corpus):
//        docVec(d) = U[d] · Σ  (= the d-th row of U scaled by Σ)
//      This is the standard LSA document projection into the k-dim
//      semantic space.
//
//   4. For query embedding (arbitrary text, may be OOV):
//        queryVec(q) = (Mᵀ_q · V) / Σ
//        where Mᵀ_q is the tf-idf row for the query text treated as
//        a new document.  Equivalently, the "folding-in" formula:
//          queryVec(q) = termRow(q) · V  · Σ^{-1}
//      (see LsaProvider+LsaVector.swift).
//
//   5. L2-normalise the resulting k-dim vector (FloatVecOps.l2Normalize).
//      Project to Engram via FloatSimHash.project (projection seed:
//      `lsaProjectionSeed`).
//
// TF-IDF weighting and the SVD: LsaProvider+Finalize.swift. The query
// fold-in formula: LsaProvider+LsaVector.swift. Constants:
// lsaProjectionSeed.swift and lsaDefaultRank.swift.
//
// The SVD kernel (JacobiSVD) lives in SubstrateML; only LSA-specific
// composition (TF-IDF matrix, folding-in) lives here.

import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
// SubstrateKernel: FloatVecOps.l2Normalize (canonical conformance-gated).
import SubstrateKernel
// SubstrateML: JacobiSVD (deterministic one-sided Jacobi SVD) and
// FloatSimHash.project (canonical projection to Engram).
import SubstrateML
import SynapseKit

// MARK: - LsaProvider

/// LSA (Latent Semantic Analysis) distributional-semantics embedding provider.
///
/// An instance builds a term-document matrix from a training corpus, runs
/// the deterministic Jacobi SVD, and then provides document and query
/// embeddings via the LSA folding-in formula.
///
/// ## Lifecycle
///
///   1. `train(document:)` — call once per training document.
///      Accumulates TF and DF statistics.
///   2. `finalize()` — converts statistics to TF-IDF weights, builds
///      the term-document matrix, runs JacobiSVD. Must be called before
///      `embed` / `embedFloat`.
///   3. `embed(_:)` / `embedFloat(_:)` — fold a new text into the
///      LSA space and return Engram / float vector.
///
/// ## Thread safety
///
/// `LsaProvider` is `Sendable`. Training is NOT concurrency-safe;
/// callers must complete all `train` calls before concurrent `embed` calls.
/// After `finalize()`, the provider is read-only.
///
/// ## Conformance
///
/// Conforms to `SynapseKit.EmbeddingProvider`.
/// modelID = "lsa-v1", modelVersion = "1.1.0".
/// Projection seed = `lsaProjectionSeed`.
///
/// Wing-scoped LSA provider for the dense recall lane.
public final class LsaProvider: EmbeddingProvider, @unchecked Sendable {

    // MARK: Properties

    public let modelID: String
    public let modelVersion: String

    /// Requested LSA rank k.
    public let rank: Int

    /// Vocabulary cap K for the dense factorization; defaults to `defaultReducedVocabCap`.
    /// Above K, selection keeps top-K informative terms. Scoped wing builds pass
    /// their full vocabulary size so rare terms remain in the bounded matrix.
    public let reducedVocabCap: Int

    /// Number of Jacobi sweeps for SVD. Pinned at 30; changing it invalidates
    /// the conformance vectors.
    public let svdSweeps: Int

    /// FloatSimHash projection seed.
    let projectionSeed: UInt64

    // ── Training-phase state ──────────────────────────────────────────

    /// Shared term-document count builder.  Owns vocab construction,
    /// encounter-order index assignment, TF counts, and DF counts.
    /// LSA reads both TF and DF from this builder for TF-IDF weighting.
    var counts: TermDocumentCounts

    // ── Post-finalize state ───────────────────────────────────────────

    /// SVD result from finalize(). Nil until finalize() is called.
    var svd: SVDResult?

    /// IDF weights, indexed by REDUCED vocabulary column.
    var idfWeights: [Float]

    /// The frozen reduced vocabulary (term → reduced column) the basis was
    /// trained on. Query projection and basis serialization key on
    /// THIS, not the full `counts.vocab`. Empty until `finalize()`.
    var basisVocab: [String: Int]

    // MARK: Initialiser

    public init(
        modelID: String = "lsa-v1",
        modelVersion: String = "1.1.0",
        rank: Int = lsaDefaultRank,
        svdSweeps: Int = 30,
        projectionSeed: UInt64 = lsaProjectionSeed,
        reducedVocabCap: Int = defaultReducedVocabCap
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.rank = max(1, rank)
        self.reducedVocabCap = max(1, reducedVocabCap)
        self.svdSweeps = max(0, svdSweeps)
        self.projectionSeed = projectionSeed
        self.counts = TermDocumentCounts()
        self.idfWeights = []
        self.basisVocab = [:]
        self.svd = nil
    }
}
