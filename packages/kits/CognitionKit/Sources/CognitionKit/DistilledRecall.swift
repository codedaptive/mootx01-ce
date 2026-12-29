// DistilledRecall.swift
//
// Distilled-payload recall recipe. `moot_recall_distilled` runs the same
// exact-search request as `moot_memory_search` (unionBest, matrixAware fusion,
// query text) and compresses each hit at read time. Payloads use whole-document
// v23 or the configured learned provider. Ranking matches exact search by
// construction. Only the payloads differ, and they are smaller.
//
// Each match carries `originalTokenCount`, the estimator over the record's full
// content. The recipe does not sum the pair. The ARIA v2 surface applies
// `DistilledSavings` to the rows it emits, after its row cap and privacy
// projection (SPEC § 4.5, inline distilled recall).
//
// Layer discipline B-1/B-2: one GLK recall call. Read-only (B-6, I-6).

import Foundation
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

// MARK: - Recipe

/// Distilled-payload recall: exact-search geometry, inline distilled hydration.
public struct DistilledRecall: Recipe {

    // MARK: Input

    public struct Input: Sendable {
        /// Query text. Drives the same BM25 + vector + matrix fusion the
        /// exact-search path runs.
        public let query: String
        /// Caller-supplied complete-form reference expansion bounds passed to
        /// ContextDistillLib. The v23 converter used here does not consume them.
        /// The recipe neither loads settings nor supplies default bounds.
        public let referenceExpansionLimits: ReferenceExpansionLimits
        /// Caller-supplied clock. It is the instant the GLK recall runs at and
        /// stamps the learned-compression scorer deadline (`now` plus
        /// `LearnedEvidenceCompressor.scorerDeadlineAllowance`); the recipe never
        /// reads the wall clock.
        public let now: Date
        /// ARIA adjective filter applied by the recall frame. Normal recall
        /// liveness, trust, and sensitivity defaults are enforced by the
        /// substrate before any payload is returned.
        public let filter: LocusKit.Filter
        /// Maximum hits to return. Default 20.
        public let limit: Int
        public let compressionStrategy: CompressionStrategy
        public let targetTokens: Int?
        /// Input-word work budget, separate from model token/context capacity.
        public let compressionWorkLimit: Int
        public let preservationPolicy: PreservationPolicy

        public init(
            query: String,
            referenceExpansionLimits: ReferenceExpansionLimits,
            now: Date,
            filter: LocusKit.Filter = .currentlyBelieve,
            limit: Int = 20,
            compressionStrategy: CompressionStrategy = .deterministic,
            targetTokens: Int? = nil,
            preservationPolicy: PreservationPolicy = .bounded,
            compressionWorkLimit: Int = 16384
        ) {
            self.compressionStrategy = compressionStrategy
            self.targetTokens = targetTokens
            self.compressionWorkLimit = min(16384, max(1, compressionWorkLimit))
            self.preservationPolicy = preservationPolicy
            self.query = query
            self.referenceExpansionLimits = referenceExpansionLimits
            self.now = now
            self.filter = filter
            self.limit = limit
        }
    }

    // MARK: Output

    public struct Output: Sendable {
        public let matches: [DistilledMatch]
        public let discrimination: DistilledDiscriminationLevel
        public let compressionResults: [CompressionResult]

        public init(matches: [DistilledMatch], discrimination: DistilledDiscriminationLevel,
                    compressionResults: [CompressionResult] = []) {
            self.compressionResults = compressionResults
            self.matches = matches
            self.discrimination = discrimination
        }
    }

    // MARK: Recipe identity

    public let name = "distilled_recall"
    public let version = "2.0.0"
    public let description =
        "Distilled recall: exact-search geometry over originals with the "
        + "whole-document compression — identical ranking to "
        + "exact search, smaller payloads, per-hit token counts."

    // One recall call; no NeuronKit capability is required.
    public let requiredCapabilities: [NeuronKitCapability] = []

    public init() {}

    // MARK: run()

    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit, scorer: nil)
    }

    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit,
        scorer: (any TokenScorer)?
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit, scorer: scorer)
    }

    /// Runs distilled recall through the supplied reads with no learned scorer.
    func run(input: Input, estate: EstateHandle, reads: some RecipeEstateReads) async throws -> Output {
        try await run(input: input, estate: estate, reads: reads, scorer: nil)
    }
}
