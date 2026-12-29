// DeclaredReadsTests.swift
//
// A storage may refuse every row operation on a table that is not declared on
// that instance. The Federation engine must never read such a refusal as a
// default ("no row", "no HLC", "no peers") and act on it, and a table a peer
// names outside the manifest is refused before any row operation reaches it.
// The read-failure gates run under both `StorageError.invalidQuery` and
// `constraintViolation`: skew replay drops a held record only when the write
// that applies it is refused, so a refused read keeps it queued whatever its
// error case. The enable-level gates use `invalidQuery` and check that the
// probe's own error reaches the caller unchanged.
//
// Every gate drives the public engine: records arrive as signed envelopes in
// the receiver's relay inbox and are applied by `pull()`, or are held for a
// newer schema and replayed by `enable()`. A gate reads the receipt, the
// skew queue and the rows, not the apply helper's return.
//
// The parked-outbox purge gates pin how a tombstone treats the CloudKit side
// table `_ck_outbox` (R-1): a Federation-only estate never touches it, a
// CloudKit ledger at another version is not attached and the purge is
// skipped, and on a CloudKit-run estate a refused purge read, or a failed
// read of the CloudKit ledger version, is one conflict. Three more pin the
// attach decision under the engine actor's reentrancy, holding a pull's
// ledger read at a gate: a pull in flight across a disable and an enable on
// another storage neither marks that storage attached nor turns its purge off,
// and two overlapping pulls in one enable attach `CKSideSchema` once.
//
// CloudKit twins: `CloudKitDeclaredReadsTests`. Rust twins carry the same
// names in snake_case; the parked-outbox purge gates are Swift only, because
// the Rust Federation engine has no parked purge.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation: a refused read is never swallowed, and an undeclared table is never touched")
struct DeclaredReadsTests {

    func makeRaw() async throws -> any Storage {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])],
            indices: [], migrations: []))
        return raw
    }

    func record(_ id: UUID, note: String = "kept", delete: Bool = false, at time: Int64,
                        version: Int = 1) -> SyncRecord {
        SyncRecord(table: "items", event: delete ? .delete : .update, rowKey: id,
                   values: delete ? nil : SyncValueMap(["id": .uuid(id), "note": .text(note)]),
                   hlc: PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1)),
                   schemaVersion: version, kitID: "TestKit")
    }

    func manifest(_ tables: [SyncedTable], version: Int = 1) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: version, zoneIdentifier: "declared-reads", tables: tables)
    }

    func manifest(_ policy: ConflictPolicy, version: Int) -> SyncManifest {
        manifest([SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)], version: version)
    }

    func note(of id: UUID, in storage: any Storage) async throws -> String? {
        let rows = try await storage.rowStore.query(table: "items", where:
            .eq(Column(table: "items", name: "id"), .uuid(id)))
        guard let row = rows.first, case .text(let note)? = row["note"] else { return nil }
        return note
    }

    /// A sender and a receiver paired over one relay, both enabled at schema
    /// version 1 under `policy`. The receiver's storage is `raw` (a fresh one
    /// unless the test passes its own), or `receiverStorage` when given, a
    /// probe over `raw`. A receiver on `raw` itself can be re-enabled later
    /// behind a probe over the same storage; the pairing is persisted in
    /// `raw`'s `_fed_peers` and reloads on that enable.
    struct PairedEngines {
        let relay: FederationRelay
        let sender: FederationSyncEngine
        let receiver: FederationSyncEngine
        let raw: any Storage
    }

    func pairedEngines(_ policy: ConflictPolicy, family: HyperplaneFamilySpec,
                               raw givenRaw: (any Storage)? = nil,
                               receiverStorage: (any Storage)? = nil) async throws -> PairedEngines {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        let raw: any Storage
        if let givenRaw { raw = givenRaw } else { raw = try await makeRaw() }
        try await sender.enable(manifest: manifest(policy, version: 1), storage: try await makeRaw())
        try await receiver.enable(manifest: manifest(policy, version: 1), storage: receiverStorage ?? raw)
        try await sender.pair(with: receiver, family: family)
        return PairedEngines(relay: relay, sender: sender, receiver: receiver, raw: raw)
    }

    /// Signs `record` as the sender's one-record batch and drops the envelope
    /// in the receiver's relay inbox, as the sender's `push()` would, so the
    /// record's HLC and schema version are exactly the test's.
    func deliver(_ record: SyncRecord, in engines: PairedEngines) async throws {
        let sender = await engines.sender.identity
        let payload = try JSONEncoder().encode([record])
        let signingBytes = envelopeSigningBytes(senderPublicKey: sender.publicKey, payloadKind: .syncRecordBatch,
                                                payload: payload, hlc: record.hlc)
        try engines.relay.send(to: await engines.receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: sender.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try sender.sign(signingBytes), hlc: record.hlc))
    }

    /// Applies an upsert for `id` at time 1000 through `pull()`, so the
    /// tombstone that follows has a row to delete.
    func seedRow(_ id: UUID, in engines: PairedEngines) async throws {
        try await deliver(record(id, note: "doomed", at: 1000), in: engines)
        let seeded = try await engines.receiver.pull()
        #expect((seeded.conflicts, seeded.pulled) == (0, 1), "the seed row is applied")
    }

    /// Plants one parked `_ck_outbox` entry for `id` on `storage`.
    func parkOutboxEntry(for id: UUID, in storage: any Storage) async throws {
        let entry = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: id.uuidString, event: .update, valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: 1200, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z", retryCount: 3, isParked: true)
        try await OutboxStore.append(entry: entry, to: storage)
        try await OutboxStore.park(id: entry.id, from: storage)
    }

    func parkedCount(for id: UUID, in storage: any Storage) async throws -> Int {
        try await OutboxStore.parkedEntries(from: storage)
            .filter { $0.tableName == "items" && $0.rowKey == id.uuidString }.count
    }
}
