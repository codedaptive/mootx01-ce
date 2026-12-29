// FederationOutboxOverflowProbeTests.swift
//
// Regression test for a one-commit outbox overflow: one commit of more than 1024 row
// changes must reach the Federation outbox in full.
//
// FederationSyncEngine fills `_fed_outbox` only from the storage observer stream
// (recordOutbound). The SQLite backend delivers the row changes of a commit after
// COMMIT through unbounded observer streams, so no change of a large commit may
// be dropped before recordOutbound sees it.
//
// The test. One SQLite transaction inserts 1,100 rows into a federated
// (manifest-declared) table of an enabled engine. After its observer drains it must
// hold exactly 1,101 entries (1 warm-up + the 1,100 of the transaction). A
// shortfall is a dropped row.
//
// The warm-up row is written through the normal path and waited on before the
// transaction, so the subscription is known to be live before the commit under
// test. The probed quantity is the 1,100 rows of that single transaction; the
// warm-up counts only as the "1" in the expected total.
//
// Setup failures throw, so they are reported as errors. Only the final count
// assertion is an outbox overflow finding.

import Testing
import Foundation
import ConvergenceKit
import ConvergenceKitFederationTestSupport
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitSQLite

@Suite("Federation outbox overflow probe (K-356)")
struct FederationOutboxOverflowProbeTests {

    // MARK: - Constants

    /// The engine's outbox table (FederationStateActor.fedOutboxTable).
    static let outboxTable = "_fed_outbox"
    /// Rows in the single probed transaction.
    static let bulkRowCount = 1_100
    /// How long the warm-up row may take to reach the outbox.
    static let warmUpBudget: Duration = .seconds(30)
    /// Interval between outbox counts.
    static let pollInterval: Duration = .milliseconds(10)

    // MARK: - Errors

    /// Raised when the probe cannot start. It is a thrown error, not a count
    /// shortfall, so a setup failure is never read as the overflow finding.
    struct SetupError: Error, CustomStringConvertible {
        let description: String
    }

    // MARK: - Helpers

    static func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    /// Wait, bounded by `warmUpBudget`, until the warm-up row is in the outbox.
    static func awaitWarmUp(storage: any Storage) async throws {
        let clock = ContinuousClock()
        let start = clock.now
        while true {
            let count = try await FedOutboxStore.count(from: storage, table: outboxTable)
            if count >= 1 { return }
            if clock.now - start >= warmUpBudget {
                throw SetupError(description:
                    "warm-up row never reached \(outboxTable) within \(warmUpBudget); "
                    + "the subscription is not live, so this is a setup failure, not a K-356 count")
            }
            try await Task.sleep(for: pollInterval)
        }
    }

    // MARK: - Probe

    // slow: 1,100 observer appends, each its own serializable outbox transaction with HLC metadata; 1,025 rows is the smallest batch past the 1,024-change bound this probes.
    @Test
    func singleTransactionOf1100RowsFillsOutboxWith1100Entries() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("convergence-k356-probe-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: directory.appendingPathComponent("estate.sqlite"),
                busyTimeout: 5.0
            )
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                    primaryKey: ["id"]
                )
            ]
        ))

        let engine = FederationSyncEngine()
        try await engine.enable(manifest: Self.makeManifest(), storage: storage)

        do {
            // Warm-up: one row in its own commit, proving the subscription is live.
            _ = try await storage.rowStore.insert(table: "items", values: [
                "id": .uuid(UUID()), "note": .text("warm-up"), "flags": .bitmap(0),
            ])
            try await Self.awaitWarmUp(storage: storage)

            // Probe: 1,100 distinct keys in one transaction.
            let ids = (0..<Self.bulkRowCount).map { _ in UUID() }
            try await storage.transaction(isolation: .serializable) { txn in
                for (index, id) in ids.enumerated() {
                    _ = try await txn.rowStore.insert(table: "items", values: [
                        "id": .uuid(id), "note": .text("bulk-\(index)"), "flags": .bitmap(0),
                    ])
                }
            }

            let expected = 1 + Self.bulkRowCount
            let itemRows = try await storage.rowStore.count(table: "items", where: nil)
            try await FederationObserverDrain.wait(storage: storage, manifest: Self.makeManifest(), markers: [
                FederationDrainMarker(table: "items", row: [
                    "id": .uuid(UUID()), "note": .text("drain-marker"), "flags": .bitmap(0)
                ])
            ])
            let outboxCount = try await FedOutboxStore.count(from: storage, table: Self.outboxTable)
            try await engine.disable()
            await storage.close()

            let shortfall = expected - outboxCount
            let verdict = shortfall >= 0
                ? "K-356 drop of \(shortfall)"
                : "surplus of \(-shortfall) (duplicate entries)"
            #expect(
                outboxCount == expected,
                "outbox has \(outboxCount) of \(expected) entries (warm-up 1 + 1100); \(verdict) (items holds \(itemRows) rows; observer drained)"
            )
        } catch {
            try? await engine.disable()
            await storage.close()
            throw error
        }
    }
}
