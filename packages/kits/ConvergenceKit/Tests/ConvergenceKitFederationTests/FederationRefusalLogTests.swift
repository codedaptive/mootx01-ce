// FederationRefusalLogTests.swift
//
// A refused inbound record writes one log line that names its table and key, with
// no values (ruling 2S21l Q4 A, CONVERGENCEKIT_SPEC B-18). The lines are read
// through `InboundRefusalLog.tap`, bound for the pulling task.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// Collects tapped lines across the engine's actor hops.
private final class Lines: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [String] = []
    func append(_ line: String) { lock.lock(); stored.append(line); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return stored }
}

@Suite("Federation inbound refusal log")
struct FederationRefusalLogTests {

    private func storage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])]))
        return storage
    }

    private func manifest(_ kit: String) -> SyncManifest {
        SyncManifest(kitID: kit, schemaVersion: 1, zoneIdentifier: "zone-test",
                     tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)])
    }

    @Test("each refused inbound record logs its table and key and no value")
    func eachRefusedRecordLogsItsTableAndKey() async throws {
        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay), engineB = FederationSyncEngine(relay: relay)
        let storageA = try await storage(), storageB = try await storage()
        try await engineA.enable(manifest: manifest("TestKit"), storage: storageA)
        // B runs another kit: every record A sends is refused (kit mismatch).
        try await engineB.enable(manifest: manifest("OtherKit"), storage: storageB)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 0x2521_D4))

        let secret = "peer-secret-value"
        let keys = [UUID(), UUID()]
        for key in keys {
            _ = try await storageA.rowStore.upsert(table: "items",
                values: ["id": .uuid(key), "note": .text(secret)], conflictColumns: ["id"])
        }
        // The observer fills the outbox on a background task: push until both ship.
        var pushed = 0
        // The deadline only bounds failure; stop once both records ship.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while pushed < keys.count && ContinuousClock.now < deadline {
            pushed += try await engineA.push().pushed
            if pushed < keys.count { try await Task.sleep(nanoseconds: 20_000_000) }
        }
        #expect(pushed == keys.count)

        let lines = Lines()
        let receipt = try await InboundRefusalLog.$tap.withValue({ lines.append($0) }) {
            try await engineB.pull()
        }
        #expect(receipt.conflicts == keys.count, "both records refused")
        #expect(lines.all.count == keys.count, "one line per refused record: \(lines.all)")
        for key in keys {
            let line = try #require(lines.all.first { $0.contains(key.uuidString.lowercased()) }, "a line names \(key)")
            #expect(line.contains("table=items") && line.contains("kit mismatch"), "\(line)")
            #expect(!line.contains(secret), "no value is logged: \(line)")
        }
        try await engineA.disable(); try await engineB.disable()
    }

    @Test("a refused record for a table this manifest does not declare is logged by the table's length, through the engine")
    func theEngineLogsAnUndeclaredTableByLength() async throws {
        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay), engineB = FederationSyncEngine(relay: relay)
        let storageA = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storageA.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"]),
            TableDeclaration(name: "ghosts", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])]))
        // A declares `ghosts`; B, the same kit, does not.
        let senderManifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "zone-test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC),
            SyncedTable(name: "ghosts", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)])
        try await engineA.enable(manifest: senderManifest, storage: storageA)
        try await engineB.enable(manifest: manifest("TestKit"), storage: try await storage())
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 0x2521_D5))
        let key = UUID()
        _ = try await storageA.rowStore.upsert(table: "ghosts",
            values: ["id": .uuid(key), "note": .text("peer-secret-value")], conflictColumns: ["id"])
        let pushed = try await pushUntilNonzero(engineA)
        #expect(pushed == 1)
        let lines = Lines()
        let receipt = try await InboundRefusalLog.$tap.withValue({ lines.append($0) }) { try await engineB.pull() }
        #expect(receipt.conflicts == 1)
        #expect(lines.all.count == 1, "\(lines.all)")
        let line = try #require(lines.all.first)
        #expect(line.contains("table=<unknown len=6>") && line.contains("unknown table"), "\(line)")
        #expect(!line.contains("ghosts") && !line.contains("peer-secret-value"), "\(line)")
        #expect(line.contains(key.uuidString.lowercased()), "\(line)")
        try await engineA.disable(); try await engineB.disable()
    }

    @Test("an undeclared table name is written by its length only, so a newline cannot forge a line")
    func anUndeclaredTableNameIsNeverWrittenAsSent() {
        // A combining sequence: 2 Characters, 3 Unicode scalars. The label counts scalars.
        let forged = "drawers\nrefused inbound record: table=kg_facts e\u{301}\u{1F600}"
        let line = InboundRefusalLog.line(table: InboundRefusalLog.tableLabel(forged, declared: false),
                                          key: UUID().uuidString.lowercased(), reason: "unknown table")
        #expect(!line.contains("\n") && !line.contains("kg_facts"), "\(line)")
        #expect(line.contains("table=<unknown len=\(forged.unicodeScalars.count)>"))
        #expect(InboundRefusalLog.tableLabel("items", declared: true) == "items")
    }
}
