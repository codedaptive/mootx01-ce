// Checks the shared conflict-policy vectors through Federation's receive path.
// The Rust twin, rust/tests/conflict_policy_vector_tests.rs, reads the same file.
// Expected outcomes come from SPEC B-4.

import Foundation
import Testing
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

private struct ConflictPolicyFixture: Decodable, Sendable {
    let description: String
    let kitID: String
    let schemaVersion: Int
    let table: String
    let vectors: [ConflictPolicyVector]
}

private struct ConflictPolicyVector: Decodable, Sendable, CustomStringConvertible {
    struct Step: Decodable, Sendable {
        struct Expected: Decodable, Sendable {
            let value: String?
            let pulled: Int
            let conflicts: Int
        }
        let event: SyncEventKind
        let value: String?
        let hlc: Int64
        let expect: Expected
    }
    let name: String
    let policy: ConflictPolicy
    let allowsTombstones: Bool
    let rule: String
    let note: String?
    let steps: [Step]
    var description: String { name }
}

private func loadConflictPolicyFixture() throws -> ConflictPolicyFixture {
    let root = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
    let data = try Data(contentsOf: root.appendingPathComponent("conflict-policy-vectors.json"))
    return try JSONDecoder().decode(ConflictPolicyFixture.self, from: data)
}

@Suite("Conflict policy vectors")
struct ConflictPolicyVectorTests {
    @Test("Fixture contains every vector and policy group")
    func fixtureCoverage() throws {
        let vectors = try loadConflictPolicyFixture().vectors
        let expectedNames = Set((1...10).map { "L\($0)" } + (1...5).map { "A\($0)" }
            + (1...6).map { "T\($0)" } + (1...4).map { "R\($0)" } + (1...4).map { "W\($0)" })
        #expect(vectors.count == 29)
        #expect(Set(vectors.map(\.name)) == expectedNames)
        let groups = Set(vectors.map { "\($0.policy.rawValue):\($0.allowsTombstones)" })
        #expect(groups == Set(["lastWriterWinsByHLC:false", "appendOnly:false", "appendOnly:true",
                               "remoteWins:false", "localWins:false"]))
    }

    @Test("Each conflict policy vector", arguments: (try? loadConflictPolicyFixture().vectors) ?? [])
    fileprivate func eachConflictPolicyVector(_ vector: ConflictPolicyVector) async throws {
        let fixture = try loadConflictPolicyFixture()
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)
        let raw = try await makeRaw(fixture)
        let manifest = SyncManifest(kitID: fixture.kitID, schemaVersion: fixture.schemaVersion,
                                    zoneIdentifier: "conflict-policy-vectors", tables: [
            SyncedTable(name: fixture.table, primaryKeyColumn: "id", conflictPolicy: vector.policy,
                        allowsTombstones: vector.allowsTombstones)])
        try await sender.enable(manifest: manifest, storage: try await makeRaw(fixture))
        try await receiver.enable(manifest: manifest, storage: raw)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x5217_01))
        let id = UUID()
        for (index, step) in vector.steps.enumerated() {
            let values = step.value.map { SyncValueMap(["id": .uuid(id), "note": .text($0)]) }
            let record = SyncRecord(table: fixture.table, event: step.event, rowKey: id, values: values,
                hlc: PackedHLC(HLC(physicalTime: step.hlc, logicalCount: 0, nodeID: 1)),
                schemaVersion: fixture.schemaVersion, kitID: fixture.kitID)
            try await deliver(record, sender: sender, receiver: receiver, relay: relay)
            let receipt = try await receiver.pull()
            let rows = try await raw.rowStore.query(table: fixture.table, where:
                .eq(Column(table: fixture.table, name: "id"), .uuid(id)))
            let label = "\(vector.name) step \(index + 1)"
            #expect(receipt.pulled == step.expect.pulled, "\(label): pulled")
            #expect(receipt.conflicts == step.expect.conflicts, "\(label): conflicts")
            if let expected = step.expect.value {
                #expect(rows.count == 1, "\(label): row exists")
                #expect(rows.first?["note"] == .text(expected), "\(label): note")
            } else {
                #expect(rows.isEmpty, "\(label): row absent")
            }
        }
        try await sender.disable()
        try await receiver.disable()
    }

    private func makeRaw(_ fixture: ConflictPolicyFixture) async throws -> any Storage {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(kitID: fixture.kitID, version: fixture.schemaVersion, tables: [
            TableDeclaration(name: fixture.table, columns: [.uuid("id"), .text("note")], primaryKey: ["id"])],
            indices: [], migrations: []))
        return raw
    }

    private func deliver(_ record: SyncRecord, sender: FederationSyncEngine,
                         receiver: FederationSyncEngine, relay: FederationRelay) async throws {
        let identity = await sender.identity
        let payload = try JSONEncoder().encode([record])
        let bytes = envelopeSigningBytes(senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch,
                                         payload: payload, hlc: record.hlc)
        try relay.send(to: await receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try identity.sign(bytes), hlc: record.hlc))
    }
}
