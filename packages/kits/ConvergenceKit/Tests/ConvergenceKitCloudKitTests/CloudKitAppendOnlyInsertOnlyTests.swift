// CloudKitAppendOnlyInsertOnlyTests.swift
//
// An `appendOnly` table is write-once on the receiving side (SPEC B-4,
// PLAYGROUND Rule 2, rulings S-217 and S-218), on the CloudKit engine: a
// remote record is inserted only when its row is absent. A record for a row
// this estate already holds is a silent no-op, whether its values match the
// held row or differ from it; the pull counts it as pulled, not as a conflict.
// A table that `allowsTombstones` keeps its sync-HLC gate (a record at or below
// the stored sync HLC is skipped) and takes a remote delete through the LWW
// tombstone arm; a table without tombstones ignores a remote delete.
//
// Every gate drives the public engine (`enable`, `pull`) against the cloud
// fake. The fake returns the whole zone on every pull, and a record seeded
// under a row's record ID replaces the one before it, so each pull below
// applies exactly the record last seeded for the row. A held row is always
// seeded by a pull, never by a local write.
//
// Federation twins: `AppendOnlyInsertOnlyTests`. Rust twins carry the
// Federation names in snake_case.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

@Suite("CloudKit: an appendOnly table inserts a remote row only when it is absent")
struct CloudKitAppendOnlyInsertOnlyTests {

    /// `TwoEstateFixture.manifest`'s zone with one `appendOnly` `items` table,
    /// with or without tombstones.
    private func manifest(allowsTombstones: Bool, version: Int = 1) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: version,
                     zoneIdentifier: TwoEstateFixture.manifest.zoneIdentifier,
                     tables: [SyncedTable(name: "items", direction: .bidirectional, primaryKeyColumn: "id",
                                          conflictPolicy: .appendOnly, allowsTombstones: allowsTombstones)])
    }

    /// An `items` row as the cloud fake serves it.
    private func cloudRow(_ id: UUID, title: String, at time: Int64, version: Int = 1) throws -> CKRecord {
        try CKRecordMapping.record(
            from: ["id": .uuid(id), "title": .text(title)], table: "items", rowKey: id,
            hlc: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
            schemaVersion: version, kitID: "TestKit", zone: TwoEstateFixture.zoneID)
    }

    /// An `items` tombstone as the cloud fake serves it.
    private func cloudTombstone(_ id: UUID, at time: Int64) -> CKRecord {
        CKRecordMapping.tombstoneRecord(
            rowKey: id, table: "items", kitID: "TestKit",
            deleteHLC: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
            schemaVersion: 1, zone: TwoEstateFixture.zoneID)
    }

    /// An engine over a fresh cloud fake, enabled on a fresh fixture storage.
    private struct Harness {
        let engine: CloudKitSyncEngine
        let cloud: CloudZoneFake
        let raw: any Storage
    }

    private func harness(allowsTombstones: Bool) async throws -> Harness {
        let raw = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: manifest(allowsTombstones: allowsTombstones), storage: raw)
        return Harness(engine: engine, cloud: cloud, raw: raw)
    }

    /// Seeds `record` in the cloud fake and returns the engine's pull receipt.
    private func pull(_ record: CKRecord, in h: Harness) async throws -> SyncReceipt {
        await h.cloud.seed(record: record)
        return try await h.engine.pull()
    }

    /// Seeds row `id` with title "first" at HLC 1000 through a pull.
    private func seed(_ id: UUID, in h: Harness) async throws {
        let receipt = try await pull(cloudRow(id, title: "first", at: 1000), in: h)
        #expect((receipt.pulled, receipt.conflicts) == (1, 0), "the seeding record is applied")
    }

    /// The `title` of the `items` row `id`, or nil when the row is absent.
    private func title(of id: UUID, in raw: any Storage) async throws -> String? {
        let rows = try await raw.rowStore.query(table: "items", where:
            .eq(Column(table: "items", name: "id"), .uuid(id)))
        guard let row = rows.first, case .text(let title)? = row["title"] else { return nil }
        return title
    }

    private func rowCount(in raw: any Storage) async throws -> Int {
        try await raw.rowStore.count(table: "items", where: nil)
    }

    /// Shared body of vectors 1 and 6: a later record with a different value
    /// for a held row is not applied, and is pulled, not a conflict.
    private func heldRowDifferingRecordIsNotApplied(allowsTombstones: Bool) async throws {
        let h = try await harness(allowsTombstones: allowsTombstones)
        let id = UUID()
        try await seed(id, in: h)

        let receipt = try await pull(cloudRow(id, title: "second", at: 2000), in: h)
        #expect(try await title(of: id, in: h.raw) == "first", "the held row keeps its first value")
        #expect(try await rowCount(in: h.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the no-op counts as pulled")
        #expect(receipt.conflicts == 0, "the no-op is not a conflict")
        try await h.engine.disable()
    }

    /// Vector 1.
    @Test("appendOnly: a differing record for a held row is not applied")
    func appendOnlyHeldRowDifferingRecordIsNotApplied() async throws {
        try await heldRowDifferingRecordIsNotApplied(allowsTombstones: false)
    }

    /// Vector 2: the fake serves the same record again on the second pull.
    @Test("appendOnly: an identical redelivery is a no-op")
    func appendOnlyIdenticalRedeliveryIsNoop() async throws {
        let h = try await harness(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: h)

        let receipt = try await h.engine.pull()
        #expect(try await title(of: id, in: h.raw) == "first", "the row is unchanged")
        #expect(try await rowCount(in: h.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the redelivery counts as pulled")
        #expect(receipt.conflicts == 0, "the redelivery is not a conflict")
        try await h.engine.disable()
    }

    /// Vector 3.
    @Test("appendOnly: a record for an absent row is inserted")
    func appendOnlyAbsentRowIsInserted() async throws {
        let h = try await harness(allowsTombstones: false)
        let id = UUID()

        let receipt = try await pull(cloudRow(id, title: "first", at: 1000), in: h)
        #expect(try await title(of: id, in: h.raw) == "first", "the row holds the record's values")
        #expect(try await rowCount(in: h.raw) == 1, "exactly one row")
        #expect(receipt.pulled == 1, "the insert counts as pulled")
        #expect(receipt.conflicts == 0, "the insert is not a conflict")
        try await h.engine.disable()
    }

    /// Vector 4.
    @Test("appendOnly with tombstones: a newer remote delete deletes the row")
    func appendOnlyTombstoneTableRemoteDeleteDeletes() async throws {
        let h = try await harness(allowsTombstones: true)
        let id = UUID()
        try await seed(id, in: h)

        _ = try await pull(cloudTombstone(id, at: 2000), in: h)
        #expect(try await title(of: id, in: h.raw) == nil, "the row is gone")
        #expect(try await rowCount(in: h.raw) == 0, "no row remains")
        try await h.engine.disable()
    }

    /// Vector 5.
    @Test("appendOnly without tombstones: a remote delete is ignored")
    func appendOnlyNonTombstoneTableIgnoresRemoteDelete() async throws {
        let h = try await harness(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: h)

        _ = try await pull(cloudTombstone(id, at: 2000), in: h)
        #expect(try await title(of: id, in: h.raw) == "first", "the row is present and unchanged")
        #expect(try await rowCount(in: h.raw) == 1, "exactly one row")
        try await h.engine.disable()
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
        let h = try await harness(allowsTombstones: true)
        let id = UUID()
        try await seed(id, in: h)
        _ = try await pull(cloudTombstone(id, at: 2000), in: h)
        #expect(try await rowCount(in: h.raw) == 0, "the tombstone deleted the row")

        _ = try await pull(cloudRow(id, title: "resurrected", at: 2000), in: h)
        #expect(try await title(of: id, in: h.raw) == nil, "the row stays absent")
        #expect(try await rowCount(in: h.raw) == 0, "no row remains")
        try await h.engine.disable()
    }

    /// A newer-schema record for a row already held is queued in
    /// `_ck_pending_skew`; the replay at the enable that upgrades the schema
    /// (a fresh engine at version 2 on the same storage and cloud) is a no-op
    /// on the held row and empties the queue.
    @Test("appendOnly: a skew replay of a record for a held row is a no-op")
    func appendOnlySkewReplayOfHeldRowIsNoop() async throws {
        let h = try await harness(allowsTombstones: false)
        let id = UUID()
        try await seed(id, in: h)

        let holding = try await pull(cloudRow(id, title: "second", at: 2000, version: 2), in: h)
        #expect((holding.pulled, holding.conflicts) == (0, 0), "the newer-schema record is held, not applied")
        let skew = CKSideSchema.pendingSkewTable
        #expect(try await h.raw.rowStore.count(table: skew, where: nil) == 1, "the record is held in _ck_pending_skew")
        try await h.engine.disable()

        let upgraded = CloudKitSyncEngine(containerIdentifier: nil)
        await upgraded.stateActor.setTestDatabase(h.cloud)
        try await upgraded.enable(manifest: manifest(allowsTombstones: false, version: 2), storage: h.raw)
        #expect(try await title(of: id, in: h.raw) == "first", "the replay leaves the held row unchanged")
        #expect(try await rowCount(in: h.raw) == 1, "exactly one row")
        #expect(try await h.raw.rowStore.count(table: skew, where: nil) == 0, "the skew queue is empty")
        try await upgraded.disable()
    }
}
