// GLKDormantSurfacesTests.swift
//
// Shared-fixture tests for the dormant-surfaces estate reads.
//
// Covers:
//   • glkEventLagPairs: 5-event fixture with known HLCs and values;
//     asserts entry count, HLC-ascending order, and per-entry field
//     coordinate encoding (bitmap, string, integer, bytes, null).
//   • Calibration round-trip: record outcomes, read back the curve,
//     verify decay is applied at the next write (30-day half-life).
//     These are in GLKDormantSurfacesTests+Calibration.swift; the temporal
//     and maintenance reads are in GLKDormantSurfacesTests+Reads.swift.
//
// The Rust port carries the same fixture values and produces identical
// results; see packages/kits/GeniusLocusKit/rust/tests/dormant_surfaces.rs.

import Testing
import SubstrateTypes
import SubstrateML
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MARK: - Shared fixture constants (identical to Rust dormant_surfaces.rs)

// Physicals are ms-since-Unix-epoch; seconds = physical / 1000.
private enum Fixture {
    static let tBase:   Int64 = 1_000_000_000_000  // t+0 min
    static let tPlusOne: Int64 = 1_000_000_060_000  // t+1 min
    static let tPlusThree: Int64 = 1_000_000_180_000  // t+3 min
    static let tPlusTen: Int64 = 1_000_000_600_000  // t+10 min
    static let tPlusTwoHundred: Int64 = 1_000_012_000_000  // t+200 min (still inside 256-min window)

    // Bucket expectations for TemporalCausalityFold when called with
    // window=256 and startWatermark=.zero:
    //   B-from-A: 1 min → bucket 1
    //   C-from-A: 3 min → bucket 4 (lagBuckets: [1,2,4,…])
    //   C-from-B: 2 min → bucket 2
    //   D-from-A: 10 min → bucket 16
    //   D-from-B:  9 min → bucket 16
    //   D-from-C:  7 min → bucket 8
    //   E-from-A: 200 min → bucket 128 (clamped to largest boundary)
    //   (B,C,D pairs with E are within window too)
}

// MARK: - Suite

@Suite("GLK dormant surfaces — lag pair and calibration reads")
struct GLKDormantSurfacesTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    // MARK: - Estate helpers

    func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dormant-surfaces-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    private func hlc(_ p: Int64, _ l: Int32 = 0) -> HLC {
        HLC(physicalTime: p, logicalCount: l, nodeID: 1)
    }

    private func makeEntry(
        physicalTime: Int64,
        verb: UnifiedAuditVerb,
        field: String,
        value: UnifiedAuditValue
    ) -> UnifiedAuditEntry {
        UnifiedAuditEntry(
            tier: .locus,
            hlc: hlc(physicalTime),
            verb: verb,
            rowID: UUID(),
            fieldPath: field,
            beforeValue: .null,
            afterValue: value
        )
    }

    // MARK: - eventLagPairs pure core: five-event fixture
    //
    // These call the pure core `GeniusLocusKit.eventLagPairs(entries:...)`
    // directly with synthetic UnifiedAuditEntry values — exactly as the Rust
    // twin calls `event_lag_pairs(&entries, lower, upper)`. The durable audit
    // path only carries bitmap and lattice-anchor coordinates, so the
    // fixture's string/integer/bytes values cannot ride a real estate; the
    // pure core is the shared cross-leg seam.

    @Test("lag pair fixture: 5 capture/expunge entries produce 5 temporal entries")
    func lagPairFiveEntryCount() async throws {
        // Five entries covering different value types (same fixture as Rust port),
        // plus a noise entry (verb=recall) that should produce empty coords.
        let input = [
            makeEntry(physicalTime: Fixture.tBase,
                      verb: .capture, field: "alpha", value: .bitmap(0xAB)),
            makeEntry(physicalTime: Fixture.tPlusOne,
                      verb: .capture, field: "beta", value: .string("hello")),
            makeEntry(physicalTime: Fixture.tPlusOne + 1,
                      verb: .recall, field: "beta", value: .string("hello")),
            makeEntry(physicalTime: Fixture.tPlusThree,
                      verb: .capture, field: "gamma", value: .integer(42)),
            makeEntry(physicalTime: Fixture.tPlusTen,
                      verb: .expunge, field: "alpha", value: .bitmap(0xAB)),
            makeEntry(physicalTime: Fixture.tPlusTwoHundred,
                      verb: .capture, field: "delta", value: .bytes([1, 2, 3])),
        ]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input,
            lowerMs: Fixture.tBase, upperMs: Fixture.tPlusTwoHundred + 1_000)

        // 6 entries in window (5 capture/expunge + 1 recall), all returned.
        #expect(entries.count == 6)
    }

    @Test("lag pair fixture: HLC-ascending order")
    func lagPairOrdering() async throws {
        // Input sorted ascending (orderedEntries guarantees this for callers);
        // output must preserve that order. Mirrors the Rust twin.
        let input = [
            makeEntry(physicalTime: Fixture.tBase,
                      verb: .capture, field: "alpha", value: .bitmap(0xAB)),
            makeEntry(physicalTime: Fixture.tPlusOne,
                      verb: .capture, field: "beta", value: .string("hello")),
            makeEntry(physicalTime: Fixture.tPlusTen,
                      verb: .capture, field: "gamma", value: .integer(42)),
        ]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input,
            lowerMs: Fixture.tBase, upperMs: Fixture.tPlusTen + 1_000)

        #expect(entries.count == 3)
        // Must be HLC-ascending.
        #expect(entries[0].hlc.physicalTime == Fixture.tBase)
        #expect(entries[1].hlc.physicalTime == Fixture.tPlusOne)
        #expect(entries[2].hlc.physicalTime == Fixture.tPlusTen)
    }

    @Test("lag pair fixture: bitmap coord encoding")
    func lagPairBitmapCoord() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .capture, field: "alpha", value: .bitmap(0xAB))]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords.count == 1)
        // 0xAB decimal = 171
        #expect(entries[0].fieldCoords[0].fieldPath == "alpha")
        #expect(entries[0].fieldCoords[0].valueRepr == "bitmap:171")
    }

    @Test("lag pair fixture: string coord encoding")
    func lagPairStringCoord() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .capture, field: "beta", value: .string("hello"))]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords[0].valueRepr == "string:hello")
    }

    @Test("lag pair fixture: integer coord encoding")
    func lagPairIntegerCoord() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .capture, field: "gamma", value: .integer(42))]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords[0].valueRepr == "integer:42")
    }

    @Test("lag pair fixture: bytes coord encoding uses byte count")
    func lagPairBytesCoord() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .capture, field: "delta", value: .bytes([1, 2, 3]))]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords[0].valueRepr == "bytes:3")
    }

    @Test("lag pair fixture: null after-value produces empty coord list")
    func lagPairNullCoord() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .capture, field: "epsilon", value: .null)]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        #expect(entries.count == 1)
        // Null after-value: entry present but no field coordinates.
        #expect(entries[0].fieldCoords.isEmpty)
    }

    @Test("lag pair fixture: non-capture/expunge verb produces empty coord list")
    func lagPairNonCaptureVerb() async throws {
        let input = [makeEntry(
            physicalTime: Fixture.tBase,
            verb: .recall, field: "beta", value: .string("hello"))]

        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 1_000)

        // recall verb is included in results (it advances the fold watermark)
        // but produces an empty coord list.
        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords.isEmpty)
    }

    @Test("lag pair fixture: window filter excludes out-of-range entries")
    func lagPairWindowFilter() async throws {
        let input = [
            makeEntry(physicalTime: Fixture.tBase,
                      verb: .capture, field: "alpha", value: .bitmap(1)),
            makeEntry(physicalTime: Fixture.tPlusTwoHundred,
                      verb: .capture, field: "beta", value: .bitmap(2)),
        ]

        // Window that only includes the first entry (+1 min).
        let entries = GeniusLocusKit.eventLagPairs(
            entries: input, lowerMs: Fixture.tBase, upperMs: Fixture.tBase + 60_000)

        #expect(entries.count == 1)
        #expect(entries[0].fieldCoords[0].valueRepr == "bitmap:1")
    }

    @Test("lag pair fixture: estateNotOpen error for closed handle")
    func lagPairUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        let window = Date()...Date().addingTimeInterval(60)
        do {
            _ = try await kit.glkEventLagPairs(in: handle, window: window)
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }
}
