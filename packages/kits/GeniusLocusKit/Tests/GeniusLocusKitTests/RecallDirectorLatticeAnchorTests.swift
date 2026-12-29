// RecallDirectorLatticeAnchorTests.swift
// RecallDirectorLatticeAnchorTests: GLKRecallResult.queryLatticeAnchor single derivation.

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

// MARK: - GLKRecallResult.queryLatticeAnchor single-derivation tests

/// Verifies that `GLKRecallResult.queryLatticeAnchor` is populated by the Recall
/// Director rather than by callers, enforcing the single-derivation doctrine.
///
/// Tests 33–34 from the RecallDirectorTests.swift header.
@Suite("GLKRecallResult.queryLatticeAnchor (single-derivation)", .scratchDirectory)
struct RecallDirectorLatticeAnchorTests {

    /// Open a bare in-memory estate with one drawer, no corpus or vector store.
    private func openBareEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-m4-anchor-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let frame = CaptureFrame(
            content: "rio de janeiro travel trip brazil",
            channel: .typed,
            room: "m4-anchor-tests",
            latticeAnchor: .udc("000"),
            addedBy: "m4-anchor-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, frame, now: directorCaptureNow)
        return (kit, handle)
    }

    /// Test 33: locusOnly carries nil — no sketch is compiled for pure bitmap recalls.
    @Test("locusOnly lane: queryLatticeAnchor is nil (no sketch compiled)")
    func locusOnlyCarriesNilAnchor() async throws {
        let (kit, handle) = try await openBareEstate()
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc)
        let result = try await kit.recall(handle, GLKRecallRequest(
            frame: frame, mode: .locusOnly, scoring: .raw,
            limit: 10, fallback: .failClosed,
            queryText: "Where is Rio de Janeiro?",
            origin: .internal), now: directorCaptureNow.addingTimeInterval(3_600))
        // locusOnly compiles no sketch — anchor derivation never runs.
        #expect(result.queryLatticeAnchor == nil)
        try await kit.close(handle)
    }

    /// Test 34: unionBest (no corpus registered) still compiles the no-corpus sketch
    /// path and derives the anchor exactly once inside the director.
    ///
    /// Golden pin (cross-port conformance vector): "Where is Rio de Janeiro?" anchors to QID Q8678.
    /// In Rust the same vector is pinned at the enrichment-helper level, not through
    /// the recall director: `query_anchor_golden_pin_m4` in
    /// rust/src/brain/enrichment_stage/enrichment_stage_tests.rs asserts `query_anchor` returns Q8678.
    @Test("unionBest (no corpus): queryLatticeAnchor carries pre-computed anchor")
    func unionBestPopulatesAnchor() async throws {
        let (kit, handle) = try await openBareEstate()
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc)
        let result = try await kit.recall(handle, GLKRecallRequest(
            frame: frame, mode: .unionBest, scoring: .raw,
            limit: 10, fallback: .allowDegraded,
            // Golden-pin query: "rio de janeiro" is a phrase in QIDFacts → Q8678.
            queryText: "Where is Rio de Janeiro?",
            origin: .internal), now: directorCaptureNow.addingTimeInterval(3_600))
        // The no-corpus sketch path runs QueryLatticeAnchor.derive once and stores
        // the result. "rio de janeiro" matches QIDFacts → Q8678 (cross-port pin).
        #expect(result.queryLatticeAnchor != nil)
        #expect(result.queryLatticeAnchor?.qid == "Q8678")
        #expect(result.queryLatticeAnchor?.udcCode == "")
        try await kit.close(handle)
    }
}
