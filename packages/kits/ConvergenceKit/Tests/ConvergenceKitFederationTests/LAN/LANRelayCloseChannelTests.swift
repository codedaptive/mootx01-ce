// LANRelayCloseChannelTests.swift — ConvergenceKitFederationTests
//
// Session-end determinism on LANRelay: a closed channel delivers nothing and keeps the queued entry.

import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitFederation
import ConvergenceKitFederationTestSupport
import PersistenceKit
import PersistenceKitInMemory

/// No Rust twin yet: LANRelay and LANDiscovery are Swift only for now (AGENTS.md section 7).
@Suite struct LANRelayCloseChannelTests {
    private static let manifest = SyncManifest(
        kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "LAN-close",
        tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)]
    )

    private func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])]
        ))
        return storage
    }

    /// Closing a channel retains the already queued entry; an open channel delivers it.
    @Test(arguments: [false, true])
    func queuedEntryAfterChannelClose(close: Bool) async throws {
        let transport = ClosableLANTransport()
        let relayA = LANRelay(transport: transport)
        let relayB = LANRelay(transport: transport)
        let engineA = FederationSyncEngine(relay: relayA)
        let engineB = FederationSyncEngine(relay: relayB)
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        try await engineA.enable(manifest: Self.manifest, storage: storageA)
        try await engineB.enable(manifest: Self.manifest, storage: storageB)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 1234))
        let peerKey = await engineB.identity.publicKey
        let id = UUID()
        _ = try await storageA.rowStore.insert(table: "items", values: ["id": .uuid(id), "note": .text("queued")])
        try await FederationObserverDrain.wait(storage: storageA, manifest: Self.manifest, markers: [
            FederationDrainMarker(table: "items", row: ["id": .uuid(UUID()), "note": .text("marker")])
        ])
        let before = try await FedOutboxStore.readBatch(from: storageA, table: FederationSyncEngine.outboxTable)
        #expect(before.count == 1)
        #expect(before.first.flatMap { UUID(uuidString: $0.rowKey) } == id)
        if close { relayA.closeChannel() }
        #expect(transport.isClosed == close)
        let receipt = try await engineA.push()
        let after = try await FedOutboxStore.readBatch(from: storageA, table: FederationSyncEngine.outboxTable)
        if close {
            #expect(receipt.pushed == 0)
            #expect(transport.inboxCount(for: peerKey) == 0)
            #expect(after.count == 1)
            #expect(after.first.flatMap { UUID(uuidString: $0.rowKey) } == id)
        } else {
            #expect(receipt.pushed == 1)
            #expect(transport.inboxCount(for: peerKey) == 1)
            #expect(after.isEmpty)
        }
        try await engineA.disable()
        try await engineB.disable()
        await storageA.close()
        await storageB.close()
    }
}
