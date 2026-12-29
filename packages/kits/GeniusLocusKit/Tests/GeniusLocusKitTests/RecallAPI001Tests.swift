// RecallAPI001Tests.swift
// RecallAPI001Tests: ARIA recall mode and scoring knob routing.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - ARIA recall knob routing

/// Coverage that the ARIA recallMode and scoring parameters route to
/// the correct Recall Director lanes and are accepted without error.
///
/// Tests:
///  19. locusOnlyModeSelectedViaARIAParam — mode:.locusOnly hits are .locusBitmap only
///  20. rrfScoringSelectableViaARIAParam  — scoring:.rrf on locusOnly does not throw
@Suite("RecallAPI001 ARIA recall knob routing", .scratchDirectory)
struct RecallAPI001Tests {

    // MARK: - 19. locusOnly mode produces only .locusBitmap hits

    /// Verify that GLKRecallRequest with mode:.locusOnly produces hits
    /// sourced only from .locusBitmap, confirming the ARIA recallMode
    /// parameter routes to the correct lane.
    @Test
    func locusOnlyModeSelectedViaARIAParam() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-aria-param-routing-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let frame = CaptureFrame(
            content: "aria-param-routing-test",
            channel: .typed,
            room: "test",
            latticeAnchor: .udc("000"),
            addedBy: "test",
            embeddingModelID: "test"
        )
        _ = try await kit.capture(handle, frame, now: directorCaptureNow)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .locusOnly,
            scoring: .raw,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "locusOnly recall should return at least one hit")

        for hit in result.hits {
            #expect(hit.sources.contains(.locusBitmap),
                    "locusOnly hits must be sourced from .locusBitmap; got \(hit.sources)")
            #expect(!hit.sources.contains(.corpusBM25),
                    "locusOnly hits must not include .corpusBM25")
            #expect(!hit.sources.contains(.vectorHamming),
                    "locusOnly hits must not include .vectorHamming")
        }
        try await kit.close(handle)
    }

    // MARK: - 20. .rrf scoring accepted without error on locusOnly

    /// Verify that GLKRecallRequest with scoring:.rrf does not throw and
    /// returns a non-error result. The locusOnly lane degrades gracefully
    /// (single-lane RRF = raw ordering), so this confirms the scoring field
    /// is accepted without error regardless of mode.
    @Test
    func rrfScoringSelectableViaARIAParam() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-rrf-scoring-acceptance")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let frame = CaptureFrame(
            content: "rrf-scoring-acceptance-test",
            channel: .typed,
            room: "test",
            latticeAnchor: .udc("000"),
            addedBy: "test",
            embeddingModelID: "test"
        )
        _ = try await kit.capture(handle, frame, now: directorCaptureNow)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .locusOnly,
            scoring: .rrf,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "rrf scoring on locusOnly should return hits")
        try await kit.close(handle)
    }
}
