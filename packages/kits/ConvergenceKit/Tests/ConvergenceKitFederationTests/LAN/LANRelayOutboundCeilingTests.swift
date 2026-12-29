// LANRelayOutboundCeilingTests.swift — ConvergenceKitFederationTests
//
// Outbound authorisation on LANRelay: an above-ceiling row never reaches the peer's LAN inbox.

import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitFederation
import ConvergenceKitFederationTestSupport
import PersistenceKit
import PersistenceKitInMemory

private struct CeilingAuthorizer: OutboundSyncAuthorizing {
    // An arbitrary boundary lets the test exercise both at- and above-ceiling rows.
    static let ceiling: Int64 = 2

    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        // Fail closed when the sensitivity is absent or not an integer.
        guard case .int(let sensitivity) = values["sensitivity"] else { return false }
        return sensitivity <= Self.ceiling
    }
}

/// No Rust twin yet: LANRelay and LANDiscovery are Swift only for now (AGENTS.md section 7).
@Suite struct LANRelayOutboundCeilingTests {
    /// Outbound authorisation keeps an above-ceiling row out of the peer's LAN inbox
    /// while an at-ceiling row arrives. Application storage filtering is not exercised.
    @Test func authorizerWithholdsAboveCeilingFromLANInbox() async throws {
        let transport = ClosableLANTransport()
        let engineA = FederationSyncEngine(relay: LANRelay(transport: transport))
        let engineB = FederationSyncEngine(relay: LANRelay(transport: transport))
        let schema = SchemaDeclaration(
            kitID: "TestKit", version: 1,
            tables: [TableDeclaration(
                name: "items", columns: [.uuid("id"), .text("note"), .int("sensitivity")], primaryKey: ["id"]
            )]
        )
        let storageA = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storageB = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storageA.open(schema: schema)
        try await storageB.open(schema: schema)
        var manifest = SyncManifest(
            kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "LAN-ceiling",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)]
        )
        manifest.outboundAuthorizer = CeilingAuthorizer()
        try await engineA.enable(manifest: manifest, storage: storageA)
        try await engineB.enable(manifest: manifest, storage: storageB)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 5678))
        let peerKey = await engineB.identity.publicKey
        let above = UUID()
        let at = UUID()
        _ = try await storageA.rowStore.insert(table: "items", values: [
            "id": .uuid(above), "note": .text("above"), "sensitivity": .int(CeilingAuthorizer.ceiling + 1)
        ])
        _ = try await storageA.rowStore.insert(table: "items", values: [
            "id": .uuid(at), "note": .text("at"), "sensitivity": .int(CeilingAuthorizer.ceiling)
        ])
        try await FederationObserverDrain.wait(storage: storageA, manifest: manifest, markers: [
            FederationDrainMarker(table: "items", row: [
                "id": .uuid(UUID()), "note": .text("marker"), "sensitivity": .int(0)
            ])
        ])
        let batch = try await FedOutboxStore.readBatch(from: storageA, table: FederationSyncEngine.outboxTable)
        #expect(batch.count == 1)
        #expect(batch.first.flatMap { UUID(uuidString: $0.rowKey) } == at)
        let receipt = try await engineA.push()
        #expect(receipt.pushed == 1)
        #expect(transport.inboxCount(for: peerKey) == 1)
        _ = try await engineB.pull()
        let received = try await storageB.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(at))
        )
        let withheld = try await storageB.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(above))
        )
        #expect(received.count == 1)
        #expect(received.first?["note"] == .text("at"))
        #expect(withheld.isEmpty)
        try await engineA.disable()
        try await engineB.disable()
        await storageA.close()
        await storageB.close()
    }
}
