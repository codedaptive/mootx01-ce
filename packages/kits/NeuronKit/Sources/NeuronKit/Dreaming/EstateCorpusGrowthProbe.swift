// EstateCorpusGrowthProbe.swift
//
// The production `CorpusGrowthProbe` (CorpusGrowthProbe.swift) over GeniusLocusKit.

import Foundation
import GeniusLocusKit
import OSLog

// MARK: - Production adapter

/// Production `CorpusGrowthProbe` over `GeniusLocusKit`'s surface: scoped
/// LSA maintenance (`maintainScopedLSA`), the corpus vocabulary anchor and
/// the retrain-basis duty. Lives in NeuronKit — it imports both
/// NeuronKit (`CorpusGrowthProbe`) and GeniusLocusKit, which are the
/// only two packages that see both the protocol and the GLK surface.
public struct EstateCorpusGrowthProbe: CorpusGrowthProbe {

    private let handle: EstateHandle
    private let kit: GeniusLocusKit

    private static let log = Logger(
        subsystem: NeuronKitLogging.subsystem,
        category: "NeuronKit"
    )

    /// Construct a probe over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: The estate whose Corpus growth this probe tracks.
    ///   - kit: The GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.handle = handle
        self.kit = kit
    }

    public func maintainScopedBasis(now: Date) async throws -> Bool {
        // Wing LSA is off: nothing to maintain (GeniusLocusKit.wingLSAEnabled).
        guard GeniusLocusKit.wingLSAEnabled else { return true }
        return try await kit.maintainScopedLSA(handle, now: now)
    }

    /// Current vocabulary anchor via `GeniusLocusKit.corpusVocabAnchor(handle:)`.
    public func vocabAnchor() async throws -> Int {
        try await kit.corpusVocabAnchor(handle: handle)
    }

    @discardableResult
    public func reindex(now: Date) async throws -> Bool {
        try await runRetrainBasisDuty(
            kit: kit, handle: handle, reason: .censusDebt, now: now, log: Self.log,
            prefix: "auto-reindex", retrained: "corpus retrained"
        )
    }
}
