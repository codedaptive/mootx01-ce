// ChangedColumnsPropagationTests.swift — ConvergenceKitFederationTests
//
// fieldLevelLWW stamping of changedColumns on the Federation outbound path: the
// sender stamps only the changedColumns keys in the record's columnHLCs. Columns
// that did not change carry no HLC.
//
// PersistenceKit stamps changedColumns on TableChange. ConvergenceKit reads it in
// recordOutbound for the column stamp.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import ConvergenceKitFederationTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

// MARK: - changedColumns propagation through recordOutbound

@Suite("CVK-WB4: changedColumns propagation through recordOutbound")
struct ChangedColumnsPropagationTests {

    /// changedColumns is passed through effectiveChange in recordOutbound, and the
    /// fieldLevelLWW stamp covers only those columns. The test reads the stored
    /// SyncRecord back from the durable _fed_outbox table.
    @Test("recordOutbound propagates changedColumns to strippedChange")
    func recordOutboundPropagatesChangedColumns() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "PropKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("title"), .text("body")],
                    primaryKey: ["id"]
                )
            ]
        ))

        let manifest = SyncManifest(
            kitID: "PropKit",
            schemaVersion: 1,
            zoneIdentifier: "prop-zone",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .fieldLevelLWW)]
        )

        let actor = FederationStateActor()
        try await actor.enable(manifest: manifest, storage: storage, relay: FederationRelay())
        defer { Task { await actor.disable() } }

        let rowID = UUID()

        // Inject a TableChange with changedColumns = {"title"} directly into
        // the actor's recordOutbound method. This simulates what PersistenceKit
        // emits after a title-only update.
        let change = TableChange(
            table: "items",
            event: .update,
            rowKey: rowID,
            values: ["id": .uuid(rowID), "title": .text("new-title"), "body": .text("old-body")],
            hlc: nil,
            origin: .local,
            changedColumns: Set(["title"])
        )

        await actor.recordOutbound(change)

        // changedColumns reaches the durable outbox (_fed_outbox): the stored
        // SyncRecord's columnHLCs stamps only "title", not "body". recordOutbound
        // is async and FedOutboxStore.append is awaited inside it, so the entry
        // is present when this await returns.
        let outboxCount = try await FedOutboxStore.count(
            from: storage, table: "_fed_outbox")
        #expect(outboxCount == 1, "one outbox entry must be appended for the change")

        // Decode the stored SyncRecord and verify columnHLCs covers only "title".
        let entries = try await FedOutboxStore.readBatch(from: storage, table: "_fed_outbox")
        let firstEntry = try #require(entries.first, "outbox entry must be readable")
        let record = try JSONDecoder().decode(SyncRecord.self, from: firstEntry.payload)
        let columnKeys = record.columnHLCs.map { Set($0.entries.keys) } ?? Set<String>()
        #expect(columnKeys == Set(["title"]),
            "precision fieldLevelLWW stamping must stamp only 'title', not 'body' (changedColumns propagated)")
    }
}
