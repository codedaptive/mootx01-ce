// TemporalReadsTests.swift
//
// Tests for DrawerStore.fingerprintsCaptured(in:), plus the shared suite and
// fixture. The DrawerStore.fingerprintBitSeries(bit:bucketSeconds:bucketCount:endingAt:)
// tests are in TemporalReadsTests+FingerprintBitSeries.swift.
//
// Three-row fixture with pinned capture times. Its constants (epoch offsets,
// content strings, drawer ids) are shared with the Rust fixture: a change must be
// made in both ports, or the expected values diverge.
//
// Shared fixture (epoch seconds relative to EPOCH_NOW = 1_700_100_000):
//   d1.eventTime = EPOCH_NOW        (content: temporal-fixture-alpha)
//   d2.eventTime = EPOCH_NOW + 100  (content: temporal-fixture-beta)
//   d3.eventTime = EPOCH_NOW + 200  (content: temporal-fixture-gamma)

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

private let EPOCH_NOW: TimeInterval = 1_700_100_000

private let CONTENT_A = "temporal-fixture-alpha"
private let CONTENT_B = "temporal-fixture-beta"
private let CONTENT_C = "temporal-fixture-gamma"

@Suite("TemporalReadsTests — fingerprintsCaptured and fingerprintBitSeries", .scratchDirectory)
struct TemporalReadsTests {

    func t(_ offset: TimeInterval) -> Date {
        Date(timeIntervalSince1970: EPOCH_NOW + offset)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        try await TestStorage.makeStore()
    }

    /// Build a Drawer with a specific eventTime and content string.
    private func drawer(id: String, content: String, eventTime: Date) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: content,
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(0),
            eventTime: eventTime,
            embeddingModelID: "minilm-v6"
        )
    }

    /// Insert the three-row fixture.  Returns (d1, d2, d3) for reuse in tests.
    @discardableResult
    func buildFixture(
        store: DrawerStore
    ) async throws -> (d1: Drawer, d2: Drawer, d3: Drawer) {
        let d1 = drawer(id: "tr-d1", content: CONTENT_A, eventTime: t(0))
        let d2 = drawer(id: "tr-d2", content: CONTENT_B, eventTime: t(100))
        let d3 = drawer(id: "tr-d3", content: CONTENT_C, eventTime: t(200))
        try await store.addDrawer(d1, now: t(0))
        try await store.addDrawer(d2, now: t(0))
        try await store.addDrawer(d3, now: t(0))
        return (d1, d2, d3)
    }

    // MARK: - fingerprintsCaptured(in:) tests

    @Test("fingerprintsCaptured: full window [0,+200] returns 3 fingerprints in row-id order")
    func capturedFullWindow() async throws {
        let (store, url) = try await makeStore()
        let (d1, d2, d3) = try await buildFixture(store: store)

        let result = try await store.fingerprintsCaptured(in: t(0)...t(200))

        #expect(result.count == 3)

        // ORDER BY id ASC sorts by UUID string (lexicographic), not insertion order.
        // Sort the fixture drawers by their UUID string to match SQL ordering.
        let families = EstateFingerprintFamilies(estateUUID: await store.estateUuid.uuidString)
        var sortedDrawers = [d1, d2, d3]
        sortedDrawers.sort { (a: Drawer, b: Drawer) in a.id < b.id }
        let expectedInOrder = sortedDrawers.map { families.fingerprint(of: $0) }
        #expect(result == expectedInOrder)
    }

    @Test("fingerprintsCaptured: narrow window [0,+100] returns 2 fingerprints")
    func capturedNarrowWindow() async throws {
        let (store, url) = try await makeStore()
        try await buildFixture(store: store)

        let result = try await store.fingerprintsCaptured(in: t(0)...t(100))
        #expect(result.count == 2)
    }

    @Test("fingerprintsCaptured: single-point window returns 1 fingerprint")
    func capturedSinglePoint() async throws {
        let (store, url) = try await makeStore()
        let (_, d2, _) = try await buildFixture(store: store)

        let result = try await store.fingerprintsCaptured(in: t(100)...t(100))
        #expect(result.count == 1)
        let families = EstateFingerprintFamilies(estateUUID: await store.estateUuid.uuidString)
        #expect(result[0] == families.fingerprint(of: d2))
    }

    @Test("fingerprintsCaptured: window before fixture returns empty")
    func capturedEmptyWindow() async throws {
        let (store, url) = try await makeStore()
        try await buildFixture(store: store)

        let result = try await store.fingerprintsCaptured(
            in: t(-1000)...t(-1)
        )
        #expect(result.isEmpty)
    }
}
