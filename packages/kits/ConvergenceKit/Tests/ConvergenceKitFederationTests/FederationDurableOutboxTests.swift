// FederationDurableOutboxTests.swift
//
// Durable _fed_outbox contracts. The outbox lives in the _fed_outbox side table,
// so each contract must hold across an engine reload.
//
// CONTRACT SUMMARY:
//   DUR-1: durability across engine reopen
//           Outbox entries written before disable() survive to the next enable()
//           and are delivered by the subsequent push().
//   DUR-2: push-failure-retains (throwing relay)
//           If relay.send throws, push() does NOT confirm (delete) outbox
//           entries — they remain for the next push cycle's retry.
//   DUR-3: coalescing — same (table, row_key) collapses to newest-HLC entry
//           Two writes to the same row produce one outbox entry (the newer one).
//   DUR-4: drain-on-enable — leftover entries are visible after reload
//           enable() finds outbox entries that survived from the prior run and
//           logs them. The entries are not auto-delivered (host triggers push).
//   DUR-5: echo still suppressed after reload
//           Inbound sync records applied by B do not populate B's outbox even
//           after B is disabled and re-enabled. Echo suppression fires at observe
//           time, on TableChange.origin (.syncApply). The outbox stores complete
//           SyncRecords, not TableChanges, so nothing is re-evaluated on reload.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation durable _fed_outbox contracts (CVK-WC2)")
struct FederationDurableOutboxTests {

    // MARK: - Shared helpers

    /// The side table name for direct-count queries in tests.
    /// Hardcoded rather than read from the internal fedOutboxTable constant, so the
    /// assertions do not depend on the implementation.
    let fedOutboxTableName = "_fed_outbox"

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        .text("note"),
                        .bitmap("flags"),
                    ],
                    primaryKey: ["id"]
                ),
            ]
        ))
        return storage
    }

    func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    func writeRow(_ storage: any Storage, id: UUID, note: String) async throws {
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)],
            conflictColumns: ["id"]
        )
    }

    func rowNote(_ storage: any Storage, id: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        guard case .text(let s) = rows.first?["note"] ?? .null else { return nil }
        return s
    }

    func outboxCount(_ storage: any Storage) async throws -> Int {
        try await FedOutboxStore.count(from: storage, table: fedOutboxTableName)
    }

    /// Poll until the asynchronous observer queues at least `minCount` entries.
    func waitForOutbox(_ storage: any Storage, minCount: Int) async throws {
        // The deadline only bounds failure, not a settling interval.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while ContinuousClock.now < deadline {
            let n = try await outboxCount(storage)
            if n >= minCount { return }
            try await Task.sleep(nanoseconds: 20_000_000)
        }
    }
}
