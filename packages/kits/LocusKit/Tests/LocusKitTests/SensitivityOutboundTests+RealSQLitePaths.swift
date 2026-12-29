// SensitivityOutboundTests+RealSQLitePaths.swift
//
// The real SQLite part of SensitivityOutboundTests: the backend's own observer.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {

    // MARK: - Real SQLite paths

    @Test func aLocalUpsertOfAnAboveCeilingRowReachesTheFilteredStreamAsATombstoneOnly() async throws {
        let base = try await sqliteProbe(sixTables(try OutboundVector.load().tables))
        let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        let output = observe(ceiling, "drawers")
        let (above, at) = (UUID(), UUID())
        try await ceiling.rowStore.upsert(table: "drawers", values: row(above, restricted), conflictColumns: ["id"])
        try await ceiling.rowStore.upsert(table: "drawers", values: row(at, elevated), conflictColumns: ["id"])
        expectTombstone(await output.next("the restricted upsert"), "drawers", above, "the restricted upsert")
        let passed = await output.next("the elevated upsert")
        #expect(passed?.event == .update && passed?.rowKey == at, "the elevated upsert passes as itself")
        #expect(passed?.values == row(at, elevated), "the elevated upsert keeps its values")
        await output.quiet("nothing else reaches the stream")
        #expect(try await base.rowStore.count(table: "drawers", where: nil) == 2, "both rows are stored locally")
    }

    @Test func aSqliteUpdateThatRaisesARowAboveTheCeilingEmitsATombstone() async throws {
        // Declare `id` as UUID for this SQLite update path.
        let base = try await sqliteProbe(sixTables(try OutboundVector.load().tables, uuidID: true))
        let (raised, touched) = (UUID(), UUID())
        try await store(base, "drawers", raised, elevated)
        try await store(base, "drawers", touched, elevated)
        let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        let output = observe(ceiling, "drawers", [.update])
        let byID = { (key: UUID) in StoragePredicate.eq(Column(table: "drawers", name: "id"), .text(key.uuidString.lowercased())) }
        let rows = ceiling.rowStore
        #expect(try await rows.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(restricted)], where: byID(raised)) == 1,
                "raised to restricted")
        #expect(try await rows.update(table: "drawers", values: ["operationalBitmap": .bitmap(1)], where: byID(touched)) == 1,
                "an elevated row touched")
        expectTombstone(await output.next("the raised row"), "drawers", raised, "the raised row")
        let passed = await output.next("the touched row")
        #expect(passed?.event == .update && passed?.rowKey == touched, "the touched row's update passes")
        #expect(passed?.values == [
            "id": .uuid(touched),
            "adjectiveBitmap": .bitmap(elevated),
            "operationalBitmap": .bitmap(1),
        ], "the touched row's update passes with its content")
        await output.quiet("nothing else reaches the stream")
    }

    @Test func aTierRiseTombstoneReflectedBackAsDeleteSyncDeletesNothing() async throws {
        let base = try await sqliteProbe(sixTables(try OutboundVector.load().tables))
        let key = UUID()
        try await store(base, "drawers", key, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: .secret, now: TestInstant.clock)
        let output = observe(ceiling, "drawers", [.delete])
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        let tombstone = await output.next("the retraction")
        expectTombstone(tombstone, "drawers", key, "the retraction")
        let reflected = try #require(tombstone?.rowKey, "row key")
        // The engine's tombstone predicate: the UUID and both text spellings.
        let predicate = StoragePredicate.in(Column(table: "drawers", name: "id"), [
            .uuid(reflected), .text(reflected.uuidString.lowercased()), .text(reflected.uuidString),
        ])
        #expect(try await ceiling.rowStore.deleteSync(table: "drawers", where: predicate) == 0,
                "the reflected tombstone deletes nothing")
        #expect(try await base.rowStore.count(table: "drawers", where: predicate) == 1, "the local row stays")
    }
}
