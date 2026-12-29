// DerivationSyncStorageLocalOnlyUpdateTests.swift
//
// `DerivationSyncStorage.observer` drops an update that changes only columns the
// synced table excludes (`quality_rank` on `derivation_results`): it is neither
// sent nor turned into a retraction, even when the source drawer is already gone
// by the time the observer runs. An update that also changes a synced column is
// still retracted with a body-free delete.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("DerivationSyncStorage drops updates that change only local columns")
struct DerivationSyncStorageLocalOnlyUpdateTests {
    /// One update to the observed row and whether the contract retracts it.
    struct UpdateCase: Sendable, CustomTestStringConvertible {
        let label: String
        let values: [String: TypedValue]
        let retracted: Bool
        var testDescription: String { label }
    }

    static let drawerID = "5A1C3E2B-7D4F-4E60-9B8A-0C1D2E3F4A5B"
    static let resultID = "6B2D4F3C-8E50-4F71-AC9B-1D2E3F4A5B6C"
    static let markerID = "7C3E5A4D-9F61-4082-BDAC-2E3F4A5B6C7D"

    static let updateCases: [UpdateCase] = [
        .init(label: "only quality_rank changes: no event", values: ["quality_rank": .int(2)], retracted: false),
        .init(label: "quality_rank and envelope change: body-free delete",
              values: ["quality_rank": .int(2), "envelope": .blob(Data([1]))], retracted: true),
    ]

    @Test("an update to excluded columns only is dropped in the late state", arguments: updateCases)
    func updateOfExcludedColumnsOnlyIsDropped(_ row: UpdateCase) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "local-only-update", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "derivation_results",
                  columns: [.text("id"), .text("source_id"), .blob("envelope"), .int("quality_rank")],
                  primaryKey: ["id"]),
        ]))
        _ = try await base.rowStore.insert(table: "drawers",
            values: ["id": .text(Self.drawerID), "adjectiveBitmap": .int(1)])
        for id in [Self.resultID, Self.markerID] {
            _ = try await base.rowStore.insert(table: "derivation_results", values: ["id": .text(id),
                "source_id": .text(Self.drawerID), "envelope": .blob(Data([0])), "quality_rank": .int(1)])
        }
        // The late state: a pull has deleted the source drawer before the observer runs.
        _ = try await base.rowStore.delete(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(Self.drawerID)))

        let storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        var events = storage.observer.observe(table: "derivation_results", events: [.insert, .update, .delete])
            .makeAsyncIterator()
        _ = try await base.rowStore.update(table: "derivation_results", values: row.values,
            where: .eq(Column(table: "derivation_results", name: "id"), .text(Self.resultID)))
        // The marker's delete always yields an event, after the update's in stream order.
        _ = try await base.rowStore.delete(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(Self.markerID)))

        let first = try #require(await events.next())
        #expect(first.event == .delete)
        #expect(first.values == nil, "every event here is body-free")
        #expect(first.rowKey?.uuidString == (row.retracted ? Self.resultID : Self.markerID),
                "the first event is the update's retraction, or the marker's delete when the update is dropped")
    }
}
