// CloudKitPullSkewClockTests.swift
//
// Pull-cycle accounting for the CloudKit backend.
//
// A future-schema record whose skew hold is refused at the encode
// inside PendingSkewQueue.enqueue counts as exactly one conflict, and the pull
// goes on to apply the same-schema record beside it.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKitTestSupport
@testable import ConvergenceKitCloudKit

// MARK: - Helpers

/// Zone for every record this file seeds. Distinct from the zone names the
/// other skew tests use, so a shared fixture cannot mix the two.
private let clockZoneID = CKRecordZone.ID(
    zoneName: "CVK-PULL-CLOCK",
    ownerName: CKCurrentUserDefaultName
)

/// Open InMemoryStorage with the `items` table. CKSideSchema is installed by
/// enable(), as in production, so it is not called here.
private func makeClockStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("title")],
                primaryKey: ["id"]
            )
        ],
        indices: [],
        migrations: []
    ))
    return storage
}

/// Manifest for the `items` table at the given sync schemaVersion.
private func makeClockManifest(schemaVersion: Int) -> SyncManifest {
    SyncManifest(
        kitID: "TestKit",
        schemaVersion: schemaVersion,
        zoneIdentifier: "CVK-PULL-CLOCK",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )
}

/// Build a CKRecord for `items` from `values` (as CKRecordMapping.record encodes
/// it) and seed it into the cloud fake.
private func seedClockRecord(
    into cloud: CloudZoneFake,
    rowKey: UUID,
    schemaVersion: Int,
    physicalTime: Int64,
    values: [String: TypedValue]
) async throws {
    let record = try CKRecordMapping.record(
        from: values,
        table: "items",
        rowKey: rowKey,
        hlc: HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: 1),
        schemaVersion: schemaVersion,
        kitID: "TestKit",
        zone: clockZoneID
    )
    await cloud.seed(record: record)
}

/// Collects the refusal lines written on the pulling task. The engine's state
/// actor hops off the caller's executor, so the collector is locked.
private final class RefusalLines: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [String] = []
    func append(_ line: String) { lock.lock(); stored.append(line); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return stored }
}

// MARK: - Tests

@Suite("CloudKit pull — skew clock and refusal accounting")
struct CloudKitPullSkewClockTests {

    /// A future-schema record (schemaVersion 2 against a v1 manifest)
    /// whose `at` column is 2^63 seconds is held through PendingSkewQueue.enqueue,
    /// and that encode refuses it. The refusal must count as exactly one conflict,
    /// and the pull must go on: the same-schema record in the zone is applied, and
    /// nothing is left in the skew queue. The refusal line names the hold step, so
    /// the refusal is the enqueue's and not an earlier decode's.
    ///
    /// Breaks if PullCycle.swift's `try await PendingSkewQueue.enqueue` becomes
    /// `try?`: the refusal is then not counted, and the conflict count is 0.
    @Test("S1: a refused skew hold counts one conflict, and the pull applies the good record beside it")
    func refusedHoldCountsOneConflictAndPullGoesOn() async throws {
        let storage = try await makeClockStorage()
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        let refusedKey = UUID()
        try await seedClockRecord(
            into: cloud,
            rowKey: refusedKey,
            schemaVersion: 2,
            physicalTime: 5000,
            values: [
                "id": .uuid(refusedKey),
                "title": .text("Refused"),
                "at": .timestamp(Date(timeIntervalSince1970: 0x1p63)),
            ]
        )
        let goodKey = UUID()
        try await seedClockRecord(
            into: cloud,
            rowKey: goodKey,
            schemaVersion: 1,
            physicalTime: 5001,
            values: [
                "id": .uuid(goodKey),
                "title": .text("Good row"),
            ]
        )

        try await engine.enable(manifest: makeClockManifest(schemaVersion: 1), storage: storage)
        let lines = RefusalLines()
        let receipt = try await InboundRefusalLog.$tap.withValue({ lines.append($0) }) {
            try await engine.pull()
        }

        #expect(receipt.conflicts == 1,
                "the refused hold must count as exactly one conflict, got \(receipt.conflicts)")
        #expect(receipt.pulled == 1,
                "the same-schema record must still be applied, got pulled \(receipt.pulled)")

        let held = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(held == 0, "a refused hold must leave nothing in the skew queue, got \(held)")

        let items = try await storage.rowStore.query(table: "items", where: nil)
        #expect(items.count == 1, "items must hold only the good row, got \(items.count)")
        if let row = items.first, case .text(let title) = row["title"] {
            #expect(title == "Good row", "the applied row must be the good record")
        } else {
            Issue.record("the good row is missing from items")
        }

        #expect(lines.all.contains {
            $0.contains("schema-skew hold failed") && $0.contains(refusedKey.uuidString.lowercased())
        }, "the refused record must be logged at the hold step, lines: \(lines.all)")
    }

    /// One pull holds one future-schema record. The
    /// hold's received_at is the ISO8601 form of the receipt's timestamp, and the
    /// engine's lastPullAt is that same instant: the pull reads the clock once, at
    /// its start, and every stamp it writes comes from that one read.
    @Test("T5: one pull stamps its held row, its receipt and lastPullAt from one clock read")
    func pullStampsOneClockReadOnHoldReceiptAndLastPull() async throws {
        let storage = try await makeClockStorage()
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        let heldKey = UUID()
        try await seedClockRecord(
            into: cloud,
            rowKey: heldKey,
            schemaVersion: 2,
            physicalTime: 5000,
            values: [
                "id": .uuid(heldKey),
                "title": .text("Held row"),
            ]
        )

        try await engine.enable(manifest: makeClockManifest(schemaVersion: 1), storage: storage)
        let receipt = try await engine.pull()

        let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
        #expect(rows.count == 1, "the future-schema record must be held, got \(rows.count)")
        guard let row = rows.first else { return }

        guard case .text(let receivedAt) = row["received_at"] else {
            Issue.record("received_at not found or wrong type")
            return
        }
        #expect(receivedAt == ISO8601DateFormatter().string(from: receipt.timestamp),
                "received_at must be the receipt's instant, got \(receivedAt)")

        guard case .blob(let payload) = row["payload"] else {
            Issue.record("payload not found or wrong type")
            return
        }
        let decoded = try JSONDecoder().decode(SyncRecord.self, from: payload)
        guard case .uuid(let storedID) = row["id"] else {
            Issue.record("id not found or wrong type")
            return
        }
        #expect(storedID == PendingSkewQueue.entryID(for: decoded),
                "the held row's id must be the entry id of the held record")

        let lastPull = await engine.stateActor.lastPullAt
        #expect(lastPull == receipt.timestamp,
                "lastPullAt must be the pull's own clock read, got \(String(describing: lastPull)) against receipt \(receipt.timestamp)")
    }
}
