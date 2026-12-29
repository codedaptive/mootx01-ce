// FederationInboundProjectionTests.swift: column projection contract tests (R2) for inbound enforcement in the Federation engine.
// Inbound excluded columns are dropped before apply (peer on old manifest).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory

@Suite("Projection enforcement — inbound (Federation)")
struct FederationInboundProjectionTests {

    func makeStorage(kitID: String) async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: kitID,
            version: 1,
            tables: [
                TableDeclaration(
                    name: "records",
                    columns: [.uuid("id"), .text("name"), .float("derived")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }


    @Test("inbound excluded columns are dropped — peer-sent derived value does not overwrite local")
    func inboundExcludedColumnNotWritten() async throws {
        // Sender: no exclusions — it pushes every column including 'derived'.
        let senderStorage = try await makeStorage(kitID: "InboundProjKit")
        let senderManifest = SyncManifest(
            kitID: "InboundProjKit",
            schemaVersion: 1,
            zoneIdentifier: "inbound-zone",
            tables: [SyncedTable(
                name: "records",
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )]
        )

        // Receiver: excludes 'derived' — it recomputes that column locally.
        let receiverStorage = try await makeStorage(kitID: "InboundProjKit")
        let receiverManifest = SyncManifest(
            kitID: "InboundProjKit",
            schemaVersion: 1,
            zoneIdentifier: "inbound-zone",
            tables: [SyncedTable(
                name: "records",
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC,
                excludedColumns: ["derived"]
            )]
        )

        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)

        try await sender.enable(manifest: senderManifest, storage: senderStorage)
        try await receiver.enable(manifest: receiverManifest, storage: receiverStorage)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0xB1))
        defer { Task { try? await sender.disable(); try? await receiver.disable() } }

        let rowID = UUID()

        // Receiver pre-populates its row with a locally-computed derived value (99.0).
        // Use the sync-tagged write so it does NOT enter the outbox — this row is
        // receiver-local and should not be pushed back to sender.
        _ = try await receiverStorage.rowStore.upsertSync(
            table: "records",
            values: ["id": .uuid(rowID), "name": .text(""), "derived": .float(99.0)],
            conflictColumns: ["id"]
        )

        // Sender inserts the row with name="Alice" and derived=42.0.
        // Because sender writes AFTER receiver's syncApply-tagged write, sender's
        // HLC will be newer — LWW will favour sender's 'name' value. The inbound
        // projection drops 'derived' before apply, so receiver's 'derived' stays at 99.0.
        _ = try await senderStorage.rowStore.upsert(
            table: "records",
            values: ["id": .uuid(rowID), "name": .text("Alice"), "derived": .float(42.0)],
            conflictColumns: ["id"]
        )

        let pushed = try await pushUntilNonzero(sender)
        #expect(pushed >= 1, "sender must push the row")

        _ = try await receiver.pull()

        // Verify receiver's state:
        //   'name'    must be "Alice" (non-excluded, inbound value applied by LWW)
        //   'derived' must remain 99.0 (excluded, inbound value was dropped before apply)
        let rows = try await receiverStorage.rowStore.query(
            table: "records",
            where: .eq(Column(table: "records", name: "id"), .uuid(rowID))
        )
        #expect(rows.count == 1, "receiver must have the row")
        if let row = rows.first {
            if case .text(let name) = row["name"] {
                #expect(name == "Alice",
                    "non-excluded column 'name' must be applied from inbound record")
            } else {
                Issue.record("'name' column missing or wrong type in receiver row")
            }
            if case .float(let derived) = row["derived"] {
                #expect(derived == 99.0,
                    "excluded column 'derived' must not be overwritten by inbound record; expected 99.0, got \(derived)")
            } else {
                Issue.record("'derived' column missing or wrong type in receiver row")
            }
        }
    }
}
