// AppendOnlyInsertOnlyTests.swift
//
// An `appendOnly` table is write-once on the receiving side (SPEC B-4,
// PLAYGROUND Rule 2, rulings S-217 and S-218): a remote record is inserted only
// when its row is absent. A record for a row this estate already holds is a
// silent no-op, whether its values match the held row or differ from it; the
// pull counts it as pulled, not as a conflict. A table that `allowsTombstones`
// keeps its sync-HLC gate (a record at or below the stored sync HLC is skipped)
// and takes a remote delete through the LWW tombstone arm; a table without
// tombstones ignores a remote delete.
//
// Every gate drives the public engine: records arrive as signed envelopes in
// the receiver's relay inbox and are applied by `pull()`, or are held for a
// newer schema and replayed by `enable()`. A held row is always seeded by a
// pull, never by a local write. The gates read the receipt, the skew queue and
// the rows.
//
// CloudKit twins: `CloudKitAppendOnlyInsertOnlyTests`. Rust twins carry the
// same names in snake_case.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation: an appendOnly table inserts a remote row only when it is absent")
struct AppendOnlyInsertOnlyTests {

    /// A fresh InMemory storage that declares the `items` table (S-197).
    private func makeRaw() async throws -> any Storage {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])],
            indices: [], migrations: []))
        return raw
    }

    /// An `items` record for row `id`: an upsert carrying `note`, or a
    /// tombstone when `delete` is set. Its HLC is `time` with logical count 0.
    private func record(_ id: UUID, note: String = "first", delete: Bool = false, at time: Int64,
                        version: Int = 1) -> SyncRecord {
        SyncRecord(table: "items", event: delete ? .delete : .update, rowKey: id,
                   values: delete ? nil : SyncValueMap(["id": .uuid(id), "note": .text(note)]),
                   hlc: PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1)),
                   schemaVersion: version, kitID: "TestKit")
    }

    /// The manifest with one `appendOnly` `items` table, with or without tombstones.
    private func manifest(allowsTombstones: Bool, version: Int = 1) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: version, zoneIdentifier: "append-only", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .appendOnly,
                        allowsTombstones: allowsTombstones)])
    }

    /// A sender and a receiver paired over one relay, both enabled at schema
    /// version 1. The receiver's storage is `raw`.
    private struct PairedEngines {
        let relay: FederationRelay
        let sender: FederationSyncEngine
        let receiver: FederationSyncEngine
        let raw: any Storage
    }

    private func pairedEngines(allowsTombstones: Bool) async throws -> PairedEngines {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        let raw = try await makeRaw()
        try await sender.enable(manifest: manifest(allowsTombstones: allowsTombstones), storage: try await makeRaw())
        try await receiver.enable(manifest: manifest(allowsTombstones: allowsTombstones), storage: raw)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x5217_01))
        return PairedEngines(relay: relay, sender: sender, receiver: receiver, raw: raw)
    }

    /// Signs `record` as the sender's one-record batch and drops the envelope
    /// in the receiver's relay inbox, as the sender's `push()` would, so the
    /// record's HLC and schema version are exactly the test's.
    private func deliver(_ record: SyncRecord, in engines: PairedEngines) async throws {
        let sender = await engines.sender.identity
        let payload = try JSONEncoder().encode([record])
        let signingBytes = envelopeSigningBytes(senderPublicKey: sender.publicKey, payloadKind: .syncRecordBatch,
                                                payload: payload, hlc: record.hlc)
        try engines.relay.send(to: await engines.receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: sender.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try sender.sign(signingBytes), hlc: record.hlc))
    }

    /// Delivers `record` and returns the receiver's pull receipt.
    private func pull(_ record: SyncRecord, in engines: PairedEngines) async throws -> SyncReceipt {
        try await deliver(record, in: engines)
        return try await engines.receiver.pull()
    }

    /// Seeds row `id` with note "first" at HLC 1000 through a pull.
    private func seed(_ id: UUID, in engines: PairedEngines) async throws {
        let receipt = try await pull(record(id, note: "first", at: 1000), in: engines)
        #expect((receipt.pulled, receipt.conflicts) == (1, 0), "the seeding record is applied")
    }

    /// The `note` of row `id`, or nil when the row is absent.
    private func note(of id: UUID, in raw: any Storage) async throws -> String? {
        let rows = try await raw.rowStore.query(table: "items", where:
            .eq(Column(table: "items", name: "id"), .uuid(id)))
        guard let row = rows.first, case .text(let note)? = row["note"] else { return nil }
        return note
    }

    private func rowCount(in raw: any Storage) async throws -> Int {
        try await raw.rowStore.count(table: "items", where: nil)
    }

    private func disable(_ engines: PairedEngines) async throws {
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// Shared body of vectors 1 and 6: a later record with a different value
    /// for a held row is not applied, and is pulled, not a conflict.
    private func heldRowDifferingRecordIsNotApplied(allowsTombstones: Bool) async throws {
        let engines = try await pairedEngines(allowsTombstones: allowsTombstones)
        let id = UUID()
        try await seed(id, in: engines)

        let receipt = try await pull(record(id, note: "second", at: 2000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == "first", "the held row keeps its first value")
        #expect(try await rowCount(in: engines.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the no-op counts as pulled")
        #expect(receipt.conflicts == 0, "the no-op is not a conflict")
        try await disable(engines)
    }

    /// Vector 1.
    @Test("appendOnly: a differing record for a held row is not applied")
    func appendOnlyHeldRowDifferingRecordIsNotApplied() async throws {
        try await heldRowDifferingRecordIsNotApplied(allowsTombstones: false)
    }

    /// Vector 2.
    @Test("appendOnly: an identical redelivery is a no-op")
    func appendOnlyIdenticalRedeliveryIsNoop() async throws {
        let engines = try await pairedEngines(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: engines)

        let receipt = try await pull(record(id, note: "first", at: 1000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == "first", "the row is unchanged")
        #expect(try await rowCount(in: engines.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the redelivery counts as pulled")
        #expect(receipt.conflicts == 0, "the redelivery is not a conflict")
        try await disable(engines)
    }

    /// Vector 3.
    @Test("appendOnly: a record for an absent row is inserted")
    func appendOnlyAbsentRowIsInserted() async throws {
        let engines = try await pairedEngines(allowsTombstones: false)
        let id = UUID()

        let receipt = try await pull(record(id, note: "first", at: 1000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == "first", "the row holds the record's values")
        #expect(try await rowCount(in: engines.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the insert counts as pulled")
        #expect(receipt.conflicts == 0, "the insert is not a conflict")
        try await disable(engines)
    }

    /// Vector 4.
    @Test("appendOnly with tombstones: a newer remote delete deletes the row")
    func appendOnlyTombstoneTableRemoteDeleteDeletes() async throws {
        let engines = try await pairedEngines(allowsTombstones: true)
        let id = UUID()
        try await seed(id, in: engines)

        _ = try await pull(record(id, delete: true, at: 2000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == nil, "the row is gone")
        #expect(try await rowCount(in: engines.raw) == 0, "no row remains")
        try await disable(engines)
    }

    /// Vector 5.
    @Test("appendOnly without tombstones: a remote delete is ignored")
    func appendOnlyNonTombstoneTableIgnoresRemoteDelete() async throws {
        let engines = try await pairedEngines(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: engines)

        _ = try await pull(record(id, delete: true, at: 2000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == "first", "the row is present and unchanged")
        #expect(try await rowCount(in: engines.raw) == 1, "exactly one row")
        try await disable(engines)
    }

    /// Vector 6.
    @Test("appendOnly with tombstones: a differing record for a held row is not applied")
    func appendOnlyTombstoneTableHeldRowDifferingRecordIsNotApplied() async throws {
        try await heldRowDifferingRecordIsNotApplied(allowsTombstones: true)
    }

    /// Vector 7: the tombstone's HLC is stored, and an insert at exactly that
    /// HLC is at or below it (the `<=` boundary), so it is skipped.
    @Test("appendOnly with tombstones: an insert at the tombstone's HLC does not resurrect the row")
    func appendOnlyTombstoneTableStaleInsertDoesNotResurrect() async throws {
        let engines = try await pairedEngines(allowsTombstones: true)
        let id = UUID()
        try await seed(id, in: engines)
        _ = try await pull(record(id, delete: true, at: 2000), in: engines)
        #expect(try await rowCount(in: engines.raw) == 0, "the tombstone deleted the row")

        _ = try await pull(record(id, note: "resurrected", at: 2000), in: engines)
        #expect(try await note(of: id, in: engines.raw) == nil, "the row stays absent")
        #expect(try await rowCount(in: engines.raw) == 0, "no row remains")
        try await disable(engines)
    }

    /// A newer-schema record for a row already held is queued in
    /// `_fed_pending_skew`; the replay at the enable that upgrades the schema
    /// is a no-op on the held row and empties the queue.
    @Test("appendOnly: a skew replay of a record for a held row is a no-op")
    func appendOnlySkewReplayOfHeldRowIsNoop() async throws {
        let engines = try await pairedEngines(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: engines)

        let holding = try await pull(record(id, note: "second", at: 2000, version: 2), in: engines)
        #expect((holding.pulled, holding.conflicts) == (0, 0), "the newer-schema record is held, not applied")
        let skew = FederationStateActor.fedPendingSkewTable
        #expect(try await engines.raw.rowStore.count(table: skew, where: nil) == 1,
                "the record is held in _fed_pending_skew")
        try await engines.receiver.disable()
        try await engines.receiver.enable(manifest: manifest(allowsTombstones: false, version: 2),
                                          storage: engines.raw)

        #expect(try await note(of: id, in: engines.raw) == "first", "the replay leaves the held row unchanged")
        #expect(try await rowCount(in: engines.raw) == 1, "exactly one row")
        #expect(try await engines.raw.rowStore.count(table: skew, where: nil) == 0, "the skew queue is empty")
        try await disable(engines)
    }
}
