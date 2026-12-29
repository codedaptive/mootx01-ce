// FederationObserverEncodingFailureTests.swift
//
// An observed row change that fails record encoding is reported in the engine's OSLog
// channel, withheld from the outbox without retracting the row's earlier entry or
// metadata, and the observer goes on to process later changes.
//
// Integration group: the test reads the current process's real OSLogStore.
// Over 150 lines because the test and its private helpers belong together in one suite;
// there is no shared setup file to hold the helpers.

import Testing
import Foundation
import OSLog
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation observer encoding failure: reported, withheld, not retracted")
struct FederationObserverEncodingFailureTests {

    private static let encodingTable = "observer_encoding_refusal_items"
    private static let engineLogSubsystem = "com.mootx01.kit"
    private static let engineLogCategory = "ConvergenceKitFederation.Engine"

    private func makeEncodingStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "observer-encoding-test-kit", version: 1,
            tables: [TableDeclaration(
                name: Self.encodingTable,
                columns: [.uuid("id"), .timestamp("at"), .text("note")],
                primaryKey: ["id"]
            )]
        ))
        return storage
    }

    private func writeEncodingRow(
        _ storage: any Storage, id: UUID, at: Date, note: String
    ) async throws {
        _ = try await storage.rowStore.upsert(
            table: Self.encodingTable,
            values: ["id": .uuid(id), "at": .timestamp(at), "note": .text(note)],
            conflictColumns: ["id"]
        )
    }

    private func encodingOutbox(_ storage: any Storage) async throws -> [FedOutboxEntry] {
        try await FedOutboxStore.readBatch(
            from: storage, table: FederationStateActor.fedOutboxTable
        )
    }

    /// Compare complete side-table rows, keyed by column name to ignore query order.
    /// The row-grain table has one row per primary key and uses the empty key here.
    private func encodingMetadata(
        _ storage: any Storage, sideTable: String, id: UUID
    ) async throws -> [String: [String: TypedValue]] {
        let rows = try await storage.rowStore.query(table: sideTable, where: .and([
            .eq(Column(table: sideTable, name: "table_name"), .text(Self.encodingTable)),
            .eq(Column(table: sideTable, name: "primary_key"), .text(id.uuidString))
        ]))
        var result: [String: [String: TypedValue]] = [:]
        for row in rows {
            let key: String
            if case .text(let name) = row["column_name"] { key = name } else { key = "" }
            #expect(result[key] == nil, "metadata keys must be unique")
            result[key] = row.values
        }
        return result
    }

    /// Only a positive observation ends this poll; its deadline only bounds failure.
    private func observeEncodingCondition(
        timeout: Duration = .seconds(30),
        interval: Duration = .milliseconds(10),
        _ condition: () async throws -> Bool
    ) async throws -> Bool {
        let deadline = ContinuousClock.now.advanced(by: timeout)
        repeat {
            if try await condition() { return true }
            try await Task.sleep(for: interval)
        } while ContinuousClock.now < deadline
        return false
    }

    /// Read this process's engine messages after a unique canary, for the one poll that sees the canary
    /// and the refusal lines. The saved log position avoids another wall-clock read in the fixture.
    private func encodingLogMessages(
        store: OSLogStore, position: OSLogPosition, canary: String
    ) throws -> (sawCanary: Bool, messages: [String]) {
        var sawCanary = false
        var messages: [String] = []
        for entry in try store.getEntries(at: position) {
            guard let log = entry as? OSLogEntryLog,
                  log.subsystem == Self.engineLogSubsystem,
                  log.category == Self.engineLogCategory else { continue }
            if log.composedMessage == canary { sawCanary = true; continue }
            if sawCanary { messages.append(log.composedMessage) }
        }
        return (sawCanary, messages)
    }

    // Each read of the OSLog store is costly, so the test polls it once, after the engine has run.
    @Test("observer encoding failures are reported, withheld without retraction, and processing continues")
    func observerEncodingFailureWithholdsWithoutRetractingAndContinues() async throws {
        let store = try OSLogStore(scope: .currentProcessIdentifier)
        let position = store.position(timeIntervalSinceEnd: 0)
        let canary = "federation-observer-encoding-canary-" + UUID().uuidString
        Logger(subsystem: Self.engineLogSubsystem, category: Self.engineLogCategory)
            .notice("\(canary, privacy: .public)")

        let storage = try await makeEncodingStorage()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: SyncManifest(
            kitID: "observer-encoding-test-kit", schemaVersion: 1,
            zoneIdentifier: "observer-encoding-zone",
            tables: [SyncedTable(name: Self.encodingTable, primaryKeyColumn: "id",
                                 conflictPolicy: .fieldLevelLWW)]
        ), storage: storage)
        defer { Task { try? await engine.disable() } }
        let secret = "private-observer-value-must-not-be-logged"
        let a = UUID(), b = UUID(), c = UUID()
        try await writeEncodingRow(storage, id: a, at: Date(timeIntervalSince1970: 1), note: secret)
        let aQueued = try await observeEncodingCondition {
            try await encodingOutbox(storage).contains { $0.rowKey == a.uuidString }
        }
        try #require(aQueued, "first valid observer change must queue")
        let original = try #require(try await encodingOutbox(storage).first { $0.rowKey == a.uuidString })
        let metaTable = FederationStateActor.fedSyncMetaTable
        let colsTable = FederationStateActor.fedSyncMetaColsTable
        let originalMeta = try await encodingMetadata(storage, sideTable: metaTable, id: a)
        let originalCols = try await encodingMetadata(storage, sideTable: colsTable, id: a)
        #expect(originalMeta.count == 1)
        #expect(originalMeta[""]?["is_deleted"] == .int(0))
        #expect(originalCols.count == 3)

        // 2^53+2 is finite and representable, but outside the timestamp wire bound.
        let oversized = Date(timeIntervalSince1970: 9_007_199_254_740_994)
        try await writeEncodingRow(storage, id: b, at: oversized, note: secret)
        try await writeEncodingRow(storage, id: a, at: oversized, note: secret)
        try await writeEncodingRow(storage, id: c, at: Date(timeIntervalSince1970: 2), note: secret)
        // One FIFO observer consumes this table. C's committed entry proves both
        // preceding refusals were processed, not merely that time has elapsed.
        let cQueued = try await observeEncodingCondition {
            try await encodingOutbox(storage).contains { $0.rowKey == c.uuidString }
        }
        try #require(cQueued, "observer must continue after both encoding failures")
        try await engine.disable()

        let queued = try await encodingOutbox(storage)
        #expect(queued.count == 2)
        #expect(!queued.contains { $0.rowKey == b.uuidString })
        #expect(queued.contains { $0.rowKey == c.uuidString })
        #expect(try await encodingMetadata(storage, sideTable: metaTable, id: b).isEmpty,
                "fresh refused row must have neither sync metadata nor a tombstone")
        #expect(try await encodingMetadata(storage, sideTable: colsTable, id: b).isEmpty)
        let preserved = try #require(queued.first { $0.rowKey == a.uuidString })
        #expect(preserved.id == original.id)
        #expect(preserved.payload == original.payload)
        #expect(preserved.hlcWireBytes == original.hlcWireBytes)
        #expect(try await encodingMetadata(storage, sideTable: metaTable, id: a) == originalMeta)
        #expect(try await encodingMetadata(storage, sideTable: colsTable, id: a) == originalCols)

        let refusal = "record encoding failed for \(Self.encodingTable); the change is withheld, not retracted"
        // The canary and both refusals were logged before this poll, so its first read is expected
        // to see them; the poll reads again until it does, and makes one read when the first is positive.
        var capture = (sawCanary: false, messages: [String]())
        let reported = try await observeEncodingCondition(interval: .milliseconds(200)) {
            capture = try encodingLogMessages(store: store, position: position, canary: canary)
            return capture.sawCanary && capture.messages.filter {
                $0.contains(refusal)
            }.count >= 2
        }
        try #require(capture.sawCanary, "current-process OSLog must positively return the canary")
        #expect(reported, "each refused observer change must positively report its encoding failure")
        #expect(capture.sawCanary)
        #expect(capture.messages.filter {
            $0.contains(refusal)
        }.count == 2)
        #expect(capture.messages.allSatisfy { !$0.contains(secret) },
                "engine diagnostics must not disclose row payloads")
        #expect(capture.messages.allSatisfy { !$0.contains("entry dropped") },
                "engine diagnostics must not say the entry was dropped")
        #expect(capture.messages.allSatisfy { !$0.contains(a.uuidString) && !$0.contains(b.uuidString) },
                "engine diagnostics must not name the refused row ids")
    }
}
