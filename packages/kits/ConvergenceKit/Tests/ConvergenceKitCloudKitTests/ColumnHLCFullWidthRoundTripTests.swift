// ColumnHLCFullWidthRoundTripTests.swift
//
// Column HLCs with real wall-clock magnitudes must survive a persist→read round-trip
// through ColumnHLCStore byte-exact. The column HLC is stored as the full 16-byte
// HLC.wireBytes, so no physicalTime bits are dropped.
//
// The WIRE half (JSON round-trip through the moot_sync_column_hlcs CKRecord field) is
// covered by CKRecordMappingTests.columnHLCsRealMagnitudeWireRoundTrip.

import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("Gap 6 — ColumnHLCStore full-width persist round-trip (no truncation above 2^40)")
struct ColumnHLCFullWidthRoundTripTests {

    /// Values above 2^40 - 1 do not fit in the 40 bits that HLC.packed keeps. The test
    /// magnitudes sit above this bound.
    static let truncationCeiling: Int64 = 0xFF_FFFF_FFFF // 2^40 - 1, ~1.0995e12

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestApp", version: 1, tables: []))
        try await CKSideSchema.ensure(storage: storage)
        return storage
    }

    @Test("a single column HLC with physicalTime above the truncation ceiling round-trips byte-exact")
    func singleColumnRealMagnitudeRoundTrip() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID()
        // A real 2026-ish wall-clock ms-since-epoch value.
        let original = HLC(physicalTime: 1_784_477_500_577, logicalCount: 1, nodeID: 3)
        #expect(original.physicalTime > Self.truncationCeiling, "test precondition: real magnitude")

        try await ColumnHLCStore.writeAll(
            map: ColumnHLCMap(entries: ["note": PackedHLC(original)]),
            to: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKey
        )
        let readBack = try await ColumnHLCStore.readAll(
            from: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKey
        )
        let entry = try #require(readBack.entries["note"])
        #expect(entry.physicalTime == original.physicalTime,
                "physicalTime must survive persist→read byte-exact, got \(entry.physicalTime) expected \(original.physicalTime)")
        #expect(entry.logicalCount == original.logicalCount)
        #expect(entry.nodeID == original.nodeID)
    }

    @Test("multiple columns, all above the truncation ceiling, each round-trip independently byte-exact")
    func multiColumnRealMagnitudeRoundTrip() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID()
        let originals: [String: HLC] = [
            "title": HLC(physicalTime: 1_784_477_500_577, logicalCount: 1, nodeID: 1),
            "body":  HLC(physicalTime: 1_784_477_440_577, logicalCount: 0, nodeID: 2),
            "score": HLC(physicalTime: 1_900_000_000_000, logicalCount: 42, nodeID: 15),
        ]
        for hlc in originals.values {
            #expect(hlc.physicalTime > Self.truncationCeiling, "test precondition: real magnitude")
        }
        try await ColumnHLCStore.writeAll(
            map: ColumnHLCMap(entries: originals.mapValues { PackedHLC($0) }),
            to: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKey
        )
        let readBack = try await ColumnHLCStore.readAll(
            from: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKey
        )
        #expect(readBack.entries.count == originals.count)
        for (column, original) in originals {
            let entry = try #require(readBack.entries[column], "missing column \(column) after round-trip")
            #expect(entry.physicalTime == original.physicalTime, "\(column): physicalTime must be byte-exact")
            #expect(entry.logicalCount == original.logicalCount, "\(column): logicalCount must be byte-exact")
            #expect(entry.nodeID == original.nodeID, "\(column): nodeID must be byte-exact")
        }
    }

    @Test("a physicalTime that WOULD have wrapped under the old 40-bit mask stays distinct from its wrapped alias")
    func distinctFromLegacyWrappedAlias() async throws {
        let storage = try await makeStorage()
        let rowKeyHigh = UUID()
        let rowKeyLow = UUID()
        // `wrappedAlias` is what a 40-bit mask would return for `high`. The read-back must
        // return the real value, not that alias.
        let high = HLC(physicalTime: 1_784_477_500_577, logicalCount: 1, nodeID: 1)
        let wrappedAlias = high.physicalTime & Self.truncationCeiling
        #expect(wrappedAlias != high.physicalTime, "test precondition: wrapping must actually change the value")

        try await ColumnHLCStore.writeAll(
            map: ColumnHLCMap(entries: ["note": PackedHLC(high)]),
            to: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKeyHigh
        )
        let readBack = try await ColumnHLCStore.readAll(
            from: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "widgets", primaryKey: rowKeyHigh
        )
        let entry = try #require(readBack.entries["note"])
        #expect(entry.physicalTime == high.physicalTime,
                "must read back the REAL value, not the legacy 40-bit-wrapped alias \(wrappedAlias)")
        #expect(entry.physicalTime != wrappedAlias)
        _ = rowKeyLow
    }
}
