// KGFactVerbTests+CaptureAndRetire.swift
// KGFactVerbTests: tests 1-5, captureKGFact, retireKGFact and the stale handle (suite declared in KGFactVerbTests.swift).

import Testing
import Foundation
import LocusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension KGFactVerbTests {
    // MARK: - Test 1: captureKGFact with source drawer

    /// File a fact anchored to a named drawer, then recall it through
    /// `recallKGFacts`. The fact must appear with matching SPO fields.
    @Test("captureKGFact with sourceDrawerID: fact appears in recallKGFacts")
    func captureKGFactAnchored() async throws {
        let (kit, handle) = try await openOneEstate()
        // The anchor must be a drawer that exists: the fact inherits that
        // drawer's sensitivity, so an id resolving to nothing fails the write.
        let source = try await kit.capture(
            handle,
            CaptureFrame(
                content: "anchor drawer for captureKGFact",
                channel: .typed,
                room: "kg-anchor",
                latticeAnchor: .udc("000"),
                addedBy: "kgfact-verb-tests",
                embeddingModelID: "test-embed-v1"), now: testNow)
        let sourceID = source.id

        let captured = try await kit.captureKGFact(
            handle,
            subject: "Alice",
            predicate: "knows",
            object: "Bob",
            sourceDrawerID: sourceID,
            now: testNow
        )

        let facts = try await kit.recallKGFacts(handle)
        let match = facts.first { $0.id == captured.id }
        #expect(match != nil)
        #expect(match?.subject == "Alice")
        #expect(match?.predicate == "knows")
        #expect(match?.object == "Bob")
        #expect(match?.sourceDrawerID == sourceID)
    }

    // MARK: - Test 2: captureKGFact freestanding (empty sourceDrawerID)

    /// File a freestanding fact (sourceDrawerID = "") — the unanchored
    /// sentinel accepted by GLK-VERB-EXT-01. The fact must appear in
    /// recall results; the empty sourceDrawerID must round-trip.
    @Test("captureKGFact with empty sourceDrawerID: freestanding fact appears in recall")
    func captureKGFactFreestanding() async throws {
        let (kit, handle) = try await openOneEstate()

        let captured = try await kit.captureKGFact(
            handle,
            subject: "Paris",
            predicate: "isCapitalOf",
            object: "France",
            sourceDrawerID: "",
            now: testNow
        )

        let facts = try await kit.recallKGFacts(handle)
        let match = facts.first { $0.id == captured.id }
        #expect(match != nil)
        #expect(match?.subject == "Paris")
        #expect(match?.sourceDrawerID == "")
    }

    // MARK: - Test 3: captureKGFact same SPO twice

    /// Capture the same SPO triple twice with empty sourceDrawerID.
    /// Each call generates a fresh UUID for `id`, so both rows land and
    /// both appear in recall results. captureKGFact has no SPO-level
    /// deduplication; deduplication (if needed) is a caller responsibility.
    @Test("captureKGFact same SPO twice: both rows appear in recall")
    func captureKGFactSameSPOTwice() async throws {
        let (kit, handle) = try await openOneEstate()

        let first = try await kit.captureKGFact(
            handle,
            subject: "X",
            predicate: "relatesTo",
            object: "Y",
            sourceDrawerID: "",
            now: testNow
        )
        let second = try await kit.captureKGFact(
            handle,
            subject: "X",
            predicate: "relatesTo",
            object: "Y",
            sourceDrawerID: "",
            now: testNow
        )

        // Each capture generates a distinct id, so they do not conflict.
        #expect(first.id != second.id)

        let facts = try await kit.recallKGFacts(handle)
        let ids = facts.map(\.id)
        #expect(ids.contains(first.id))
        #expect(ids.contains(second.id))
    }

    // MARK: - Test 4: retireKGFact

    /// Capture a fact then retire it by rowID. After retirement the fact
    /// must no longer appear in `recallKGFacts` (the RowState Cluster-A
    /// active filter excludes State.withdrawn = 18, which is Cluster B).
    @Test("retireKGFact: retired fact exits active recall")
    func retireKGFactExitsRecall() async throws {
        let (kit, handle) = try await openOneEstate()

        let fact = try await kit.captureKGFact(
            handle,
            subject: "Sun",
            predicate: "isStarIn",
            object: "SolarSystem",
            sourceDrawerID: "",
            now: testNow
        )

        // Confirm it is recalled before retirement.
        let before = try await kit.recallKGFacts(handle)
        #expect(before.contains { $0.id == fact.id })

        try await kit.retireKGFact(handle, rowID: fact.id, changedBy: "test-actor", now: testNow)

        // Must not appear in active recall after retirement.
        let after = try await kit.recallKGFacts(handle)
        #expect(!after.contains { $0.id == fact.id })
    }

    // MARK: - Test 5: stale handle

    /// After closing an estate, captureKGFact on the stale handle must
    /// throw `GeniusLocusKitError.estateNotOpen`.
    @Test("captureKGFact with stale handle throws estateNotOpen")
    func captureKGFactStaleHandle() async throws {
        let (kit, handle) = try await openOneEstate()
        try await kit.close(handle)

        await #expect(throws: GeniusLocusKitError.estateNotOpen(
            estateUUID: handle.estateUUID
        )) {
            _ = try await kit.captureKGFact(
                handle,
                subject: "stale",
                predicate: "test",
                object: "value",
                now: testNow
            )
        }
    }
}
