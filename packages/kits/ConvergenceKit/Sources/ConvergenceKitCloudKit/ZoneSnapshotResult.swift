// ZoneSnapshotResult.swift
//
// The result returned by takeZoneSnapshot.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - ZoneSnapshotResult

/// The result of a complete paginated zone snapshot.
///
/// All fields are derived from what `CloudKitDatabaseProtocol.fetchZoneChanges`
/// actually returned — no fabricated or assumed values. See ZoneSnapshot.swift
/// header for the truthfulness decisions that govern the floor and tombstone
/// handling.
public struct ZoneSnapshotResult: Sendable {

    /// Live record identities present in the zone at snapshot time.
    ///
    /// Tombstone records (moot_sync_deleted == 1) are removed from this set;
    /// raw CKRecord.ID deletions (deletedRecordIDs) are also removed by
    /// recordName match. This is the inventory of currently-live data.
    ///
    /// MANIFEST-SCOPING: only records whose CKRecord.recordType belongs to
    /// this manifest's synced table set appear here. Records from other
    /// zone inhabitants (device-slot registry, SecretSync, etc.) are excluded
    /// and counted in `nonManifestRecordCount` instead.
    public let inventory: Set<ZoneRecordIdentity>

    /// Per-live-record HLC, keyed by recordName (UUID string).
    ///
    /// Derived from representation-aware `CKRecordMapping.decode` on each
    /// modified record. Tombstones and raw-ID deletions do not appear here.
    /// Non-manifest records are excluded (see `nonManifestRecordCount`).
    ///
    /// LEGACYPACKED NOTE: under .legacyPacked, the decoded HLC may reflect
    /// truncated magnitudes (48/12/4 ceilings). Under .fullWidthV2, the HLC
    /// is exact and lossless.
    public let recordHLCs: [String: HLC]

    /// Maximum HLC across all live records in this snapshot.
    ///
    /// LEGACYPACKED FLOOR TRUTHFULNESS: under .legacyPacked representation, the
    /// floor is derived from post-unpack HLCs where a physicalTime above 2^48 - 1
    /// or a logicalCount above 4095 may have been truncated at the wire encoding
    /// layer. The floor is a lower bound on live record write time within the
    /// 48/12/4 domain; it should not be treated as exact above those ceilings.
    ///
    /// FULLWIDTHV2: the floor is exact across the full Int64 physicalTime,
    /// full Int32 logicalCount, and full Int32 nodeID ranges.
    ///
    /// TOMBSTONE / DELETION EXCLUSION: tombstone HLCs and raw-ID deletions are
    /// excluded from this floor. The floor covers only currently-live records.
    ///
    /// HLC.zero if the snapshot contains no live records.
    public let hlcFloor: HLC

    /// Zone ID echoed from the call arguments — confirms which zone was snapped.
    public let zoneID: CKRecordZone.ID

    /// Schema version echoed from `manifest.schemaVersion`.
    public let schemaVersion: Int

    /// Count of records observed in the zone whose CKRecord.recordType is NOT
    /// among this manifest's synced tables.
    ///
    /// A CloudKit zone is shared by multiple sub-systems: application data rows
    /// (owned by this manifest), the device-slot registry (recordType
    /// "ck_device_slot"), SecretSync records (SSDeviceCredentialV1, etc.), and
    /// any future system records that co-reside in the zone.
    ///
    /// These non-manifest records are EXCLUDED from `inventory` and `recordHLCs`
    /// — they cannot be decoded via CKRecordMapping and are not application data
    /// rows. A non-zero count is NOT an error. It simply records that the zone
    /// contains rows this manifest does not own, keeping the snapshot honest
    /// without failing on legitimate zone inhabitants.
    ///
    /// A caller who sees a non-zero count can log it for diagnostics without
    /// treating it as a failure condition.
    ///
    /// Zero for a zone that contains only manifest-table records.
    public let nonManifestRecordCount: Int

    public init(
        inventory: Set<ZoneRecordIdentity>,
        recordHLCs: [String: HLC],
        hlcFloor: HLC,
        zoneID: CKRecordZone.ID,
        schemaVersion: Int,
        nonManifestRecordCount: Int = 0
    ) {
        self.inventory = inventory
        self.recordHLCs = recordHLCs
        self.hlcFloor = hlcFloor
        self.zoneID = zoneID
        self.schemaVersion = schemaVersion
        self.nonManifestRecordCount = nonManifestRecordCount
    }
}
