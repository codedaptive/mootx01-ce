// SensitivityOutboundTests+CeilingAndReads.swift
//
// The ceiling-and-reads part of SensitivityOutboundTests: when the ceiling is lowered, and
// what the observer and the row stores read. One behaviour (reads under a lowered ceiling), so the
// file stays whole past 150 lines.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {

    // MARK: - Ceiling and reads

    @Test func theCeilingIsLoweredBeforeTheScanAndStaysLoweredWhenTheScanFails() async throws {
        let failure = StorageError.backendUnavailable(reason: "injected kg_facts read failure")
        for tables in [["kg_facts"], ["drawers", "kg_facts"]] {
            let label = "tables \(tables)"
            let fault = ReadFault(table: "kg_facts")
            let f = try await Fixture(fault: fault)
            let drawer = UUID()
            try await store(f.inner, "drawers", drawer, restricted)
            fault.arm(failure)
            let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
            f.observer.feed("drawers")
            let output = observe(ceiling, "drawers")
            await #expect(throws: failure, "\(label): the scan's error is returned") {
                try await ceiling.retractAndLowerCeiling(to: .elevated, tables: tables)
            }
            #expect(ceiling.syncCeiling == .elevated, "\(label): the ceiling stays lowered")
            if tables[0] == "drawers" {
                expectTombstone(await output.next(label), "drawers", drawer, "\(label): the earlier tombstone stays delivered")
            }
            await output.quiet("\(label): nothing else")
        }
    }

    @Test func aValuesLessUpdateWhoseRowReadFailsIsWithheld() async throws {
        let fault = ReadFault(table: "drawers")
        let f = try await Fixture(fault: fault)
        let (above, after) = (UUID(), UUID())
        try await store(f.inner, "drawers", above, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .elevated, now: TestInstant.clock)
        let upstream = f.observer.feed("drawers")
        let followed = change("drawers", .insert, after, row(after, 0))
        upstream.yield(change("drawers", .update, above, nil))
        upstream.yield(followed)
        upstream.finish()
        fault.arm(.backendUnavailable(reason: "injected drawers read failure"))
        let received = await observe(ceiling, "drawers").drain("the subscription")
        #expect(received.count == 1,
                "the update whose read failed is withheld, neither forwarded nor tombstoned: \(received)")
        expectUnchanged(received.first, followed, "the next event still passes")
    }

    @Test func theRowStoresReadTheLoweredCeiling() async throws {
        let inner = try await sqliteProbe(sixTables(try OutboundVector.load().tables))
        let held = UUID()
        try await store(inner, "drawers", held, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: inner, ceiling: .secret, now: TestInstant.clock)
        let early = ceiling.rowStore
        _ = try await early.insertSync(table: "drawers", values: row(UUID(), restricted))
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: [])
        #expect(ceiling.syncCeiling == .elevated, "the ceiling reads elevated")
        await #expect(throws: SensitivityCeilingError.self, "a row store taken before the lower") {
            _ = try await early.insertSync(table: "drawers", values: row(UUID(), restricted))
        }
        await #expect(throws: SensitivityCeilingError.self, "a row store taken after") {
            _ = try await ceiling.rowStore.insertSync(table: "drawers", values: row(UUID(), restricted))
        }
        await #expect(throws: SensitivityCeilingError.self, "a transaction's row store") {
            try await ceiling.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insertSync(table: "drawers", values: row(UUID(), restricted))
            }
        }
        let predicate = StoragePredicate.eq(Column(table: "drawers", name: "id"), .text(held.uuidString.lowercased()))
        #expect(try await early.deleteSync(table: "drawers", where: predicate) == 0,
                "a tombstone for the held restricted row deletes nothing")
        #expect(try await inner.rowStore.count(table: "drawers", where: predicate) == 1, "the held row stays")
    }

    @Test("the filtered observer reads the lowered ceiling per event")
    func theFilteredObserverReadsTheLoweredCeilingPerEvent() async throws {
        let f = try await Fixture()
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        let upstream = f.observer.feed("drawers")
        let output = observe(ceiling, "drawers")
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: [])
        let (above, at) = (UUID(), UUID())
        upstream.yield(change("drawers", .update, above, row(above, restricted)))
        let sent = change("drawers", .insert, at, row(at, elevated))
        upstream.yield(sent)
        expectTombstone(await output.next("restricted update"), "drawers", above, "restricted update")
        expectUnchanged(await output.next("elevated insert"), sent, "elevated insert")
        upstream.finish()
    }

    @Test("a retraction delivers every tombstone for 300 rows")
    func aRetractionDeliversEveryTombstoneFor300Rows() async throws {
        let keys = (0..<300).map { _ in UUID() }
        let rows = keys.map { StorageRow(values: row($0, restricted)) }
        let f = try await Fixture(rows: HeldRows(table: "drawers", rows: rows))
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        let upstream = f.observer.feed("drawers")
        let stream = ceiling.observer.observe(table: "drawers", events: everyEvent)
        // Start the output pump only after the scan, so none of the 300 events
        // drains during retraction and the stream must retain the whole batch.
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        let output = Output(stream)
        var received: Set<UUID> = []
        for _ in keys {
            let tombstone = await output.next("retraction")
            let key = try #require(tombstone?.rowKey, "the tombstone has a row key")
            expectTombstone(tombstone, "drawers", key, "retraction")
            received.insert(key)
        }
        #expect(received == Set(keys), "all 300 row keys are delivered")
        await output.quiet("no 301st tombstone")
        upstream.finish()
    }

    @Test("lowering with no row above the new ceiling emits no tombstone")
    func loweringWithNoRowAboveTheNewCeilingEmitsNoTombstone() async throws {
        let f = try await Fixture()
        try await store(f.inner, "drawers", UUID(), elevated)
        try await store(f.inner, "drawers", UUID(), 0)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        let upstream = f.observer.feed("drawers")
        let output = observe(ceiling, "drawers")
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        #expect(ceiling.syncCeiling == .elevated, "the ceiling is lowered")
        let key = UUID()
        let sent = change("drawers", .insert, key, row(key, 0))
        // Hub delivery happens inside the completed retract call, so any
        // retraction tombstone would precede this sentinel in the output.
        upstream.yield(sent)
        expectUnchanged(await output.next("the first event"), sent, "the first event is the sentinel")
        upstream.finish()
    }

    @Test("raising the ceiling updates it and emits no tombstone")
    func raisingTheCeilingUpdatesItAndEmitsNoTombstone() async throws {
        let f = try await Fixture()
        try await store(f.inner, "drawers", UUID(), restricted)
        // Start below restricted so this call exercises a raise, not a lower.
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .normal, now: TestInstant.clock)
        #expect(ceiling.syncCeiling == .normal, "the constructed ceiling is normal")
        let upstream = f.observer.feed("drawers")
        let output = observe(ceiling, "drawers")
        try await ceiling.retractAndLowerCeiling(to: .restricted, tables: ["drawers"])
        #expect(ceiling.syncCeiling == .restricted, "the ceiling is raised")
        let key = UUID()
        let sent = change("drawers", .insert, key, row(key, 0))
        // Hub delivery happens inside the completed retract call, so any
        // retraction tombstone would precede this sentinel in the output.
        upstream.yield(sent)
        expectUnchanged(await output.next("the first event"), sent, "the first event is the sentinel")
        upstream.finish()
    }
}
