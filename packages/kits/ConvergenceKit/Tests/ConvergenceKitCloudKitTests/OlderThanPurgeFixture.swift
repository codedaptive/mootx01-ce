// OlderThanPurgeFixture: the engine fixture and cloud record shapes for CloudKitOlderThanPurgeAtomicityTests.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

/// The engine fixture: one manifest, one zone, and the cloud record shapes.
enum OlderThanPurgeFixture {
    static let kitID = "TestKit"
    static let zoneName = "older-than-purge-zone"

    static var zone: CKRecordZone.ID {
        CKRecordZone.ID(zoneName: zoneName, ownerName: CKCurrentUserDefaultName)
    }

    static func manifest(schemaVersion: Int, policy: ConflictPolicy = .lastWriterWinsByHLC) -> SyncManifest {
        SyncManifest(
            kitID: kitID,
            schemaVersion: schemaVersion,
            zoneIdentifier: zoneName,
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)]
        )
    }

    /// A non-tombstone inbound record for the `items` table.
    static func decodedUpsert(_ rowKey: UUID, note: String, time: Int64, stamped: Bool = false) -> DecodedRecord {
        let hlc = OlderThanPurgeTime.hlc(time)
        var record = DecodedRecord(
            table: "items", rowKey: rowKey,
            values: ["id": .uuid(rowKey), "note": .text(note)],
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: kitID))
        if stamped {
            record.columnHLCs = ColumnHLCMap.stampAll(keys: ["id", "note"], hlc: PackedHLC(hlc))
        }
        return record
    }

    /// The remote write that wins over the seed and the pending entry: an upsert or a tombstone.
    static func remoteRecord(_ rowKey: UUID, arm: OlderThanPurgeArm) -> DecodedRecord {
        guard arm.isTombstone else {
            return decodedUpsert(rowKey, note: "remote", time: OlderThanPurgeTime.remote)
        }
        var record = DecodedRecord(
            table: "items", rowKey: rowKey, values: [:],
            syncMeta: SyncMeta(hlc: OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote),
                               schemaVersion: 1, kitID: kitID))
        record.isTombstone = true
        return record
    }

    /// The CloudKit record the cloud fake serves for the remote write.
    static func cloudRecord(_ rowKey: UUID, isTombstone: Bool) throws -> CKRecord {
        let hlc = OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote)
        guard isTombstone else {
            return try CKRecordMapping.record(
                from: ["id": .uuid(rowKey), "note": .text("remote")],
                table: "items", rowKey: rowKey, hlc: hlc,
                schemaVersion: 1, kitID: kitID, zone: zone)
        }
        return CKRecordMapping.tombstoneRecord(
            rowKey: rowKey, table: "items", kitID: kitID, deleteHLC: hlc,
            schemaVersion: 1, zone: zone)
    }
}
