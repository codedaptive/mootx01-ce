// EstateCloseStaleHandleVerbTests.swift
// T5: verbs on a closed handle raise estateNotOpen, and the fact-extraction
// reads still answer on a quiesced estate. Design notes are in
// EstateCloseStorageTests.swift.

import Testing
import Foundation
import LocusKit
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// MARK: - T5: stale-handle error after close

/// T5 — All verb calls on a closed handle must raise `.estateNotOpen`.
/// Verifies that no verb leaks through the guard after storage has been closed.
@Suite("close() — stale-handle verb error", .scratchDirectory)
struct EstateCloseStaleHandleVerbTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    @Test
    func captureOnClosedHandleRaisesEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = EstateProvisionParams(
            estateName: "StaleHandleVerbTest",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "P",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: closeStorageTestOwner, params: params, now: Self.captureNow)
        try await kit.close(handle)

        // capture must raise estateNotOpen on the closed handle.
        let frame = CaptureFrame(
            content: "test content",
            channel: .typed,
            room: "test-room",
            latticeAnchor: .udc("000"),
            addedBy: "test-agent",
            embeddingModelID: "test-model"
        )
        let thrown = await #expect(throws: (any Error).self) {
            try await kit.capture(handle, frame, now: Self.captureNow)
        }
        // The error must indicate the estate is not open.
        if let glkErr = thrown as? GeniusLocusKitError,
           case .estateNotOpen(let uuid) = glkErr {
            #expect(uuid == handle.estateUUID)
        } else {
            Issue.record("expected GeniusLocusKitError.estateNotOpen, got \(String(describing: thrown))")
        }
    }

    @Test
    func estateForOnClosedHandleRaisesEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = EstateProvisionParams(
            estateName: "StaleEstateForTest",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "P",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: closeStorageTestOwner, params: params, now: Self.captureNow)
        try await kit.close(handle)

        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.estate(for: handle)
        }
        if case .estateNotOpen(let uuid)? = thrown {
            #expect(uuid == handle.estateUUID)
        } else {
            Issue.record("expected .estateNotOpen, got \(String(describing: thrown))")
        }
    }

    enum StaleHandle: String, CaseIterable, Sendable { case closed, neverOpened }
    enum FactExtractionRead: String, CaseIterable, Sendable {
        case prepareBatch, localEligibility, preferredProducer
    }

    /// The fact-extraction reads on a handle the kit does not hold open (closed
    /// on it, or never opened on it) raise `estateNotOpen` for that handle's
    /// estate, with no permit seam called.
    @Test("fact-extraction reads on a stale handle raise estateNotOpen",
          arguments: StaleHandle.allCases, FactExtractionRead.allCases)
    func factExtractionReadsOnStaleHandleRaiseEstateNotOpen(_ stale: StaleHandle,
                                                            _ read: FactExtractionRead) async throws {
        let (opener, handle) = try await openBareEstate()
        // A second kit never opened this estate, so the handle is one it never issued.
        let kit = stale == .closed ? opener : GeniusLocusKit()
        if stale == .closed { try await opener.close(handle) }
        let work = WorkKey(sourceRevision: .init(estateID: handle.estateUUID.uuidString.lowercased(),
                                                 sourceID: "source", contentDigest: String(repeating: "a", count: 64),
                                                 contextRevision: "1"),
                           taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog",
                           targetPolicyRevision: "policy")
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            switch read {
            case .prepareBatch:
                _ = try await kit.prepareFactExtractionBatch(handle, limit: 8, now: Self.captureNow)
            case .localEligibility:
                _ = try await kit.localExecutionEligibility(for: handle, taskID: "fact-extraction",
                                                            request: .backgroundBatch)
            case .preferredProducer:
                _ = try await kit.preferredProducer(work: work, shapeIDs: [], firstOwedAt: 0, for: handle,
                                                    now: 1_709_618_828_000)
            }
        }
        if stale == .neverOpened { try await opener.close(handle) }
    }

    enum QuiescedRead: String, CaseIterable, Sendable { case eligibilityNoRow, eligibilityPermitted }

    /// A quiesced estate is still open, so the fact-extraction gate's reads
    /// answer instead of raising: quiesce refuses new work, not these reads.
    @Test("fact-extraction reads answer on a quiesced estate", arguments: QuiescedRead.allCases)
    func factExtractionReadsAnswerOnAQuiescedEstate(_ read: QuiescedRead) async throws {
        let (kit, handle) = try await openBareEstate()
        if read == .eligibilityPermitted { try await kit.permitFactExtractionForTesting(for: handle, now: Self.captureNow) }
        try await kit.quiesce(handle)
        switch read {
        case .eligibilityNoRow:
            #expect(try await kit.localExecutionEligibility(for: handle, taskID: "fact-extraction", request: .backgroundBatch)
                    == LocalExecutionReport(eligibility: .disabled, reason: "featureDisabled", maximumSources: 0))
        case .eligibilityPermitted:
            // No input provider and a background batch: the legacy host admission.
            #expect(try await kit.localExecutionEligibility(for: handle, taskID: "fact-extraction", request: .backgroundBatch)
                    == LocalExecutionReport(eligibility: .runnable, reason: "legacyHostAdmission", maximumSources: 32))
        }
        try await kit.close(handle)
    }
}
