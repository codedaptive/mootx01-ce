// ZoneSnapshot.swift
//
// Paginated read-only zone snapshot API for ConvergenceKitCloudKit.
//
// PURPOSE:
// Enables a downstream consumer (e.g. Fulcrum's dark-cutover driver) to take
// a typed, truthful inventory of a CloudKit zone without touching Storage or
// triggering any apply side-effects. The snapshot is driven entirely through
// CloudKitDatabaseProtocol so test fakes provide the database without any
// network or iCloud container.
//
// KEY TRUTHFULNESS DECISIONS (must not be papered over):
//
// 1. HLC FLOOR UNDER LEGACYPACKED:
//    Under the .legacyPacked representation, physicalTime is truncated to 48
//    bits, logicalCount to 12 bits, and nodeID to 4 bits at the wire encoding
//    layer (CKRecordMapping). The decoded HLC values reflect post-unpack
//    magnitudes — if physicalTime or logicalCount exceeded the domain, the
//    decoded value differs from the original. The floor is computed over the
//    decoded (post-unpack) HLCs, which may reflect truncated magnitudes.
//    Under .fullWidthV2, all three components are lossless; the floor is exact.
//    ZoneSnapshotResult.hlcFloor documents this clearly; callers must not treat
//    a legacyPacked floor as an exact bound above the 48/12/4 ceilings.
//
// 2. TOMBSTONE HLC TRUTHFULNESS:
//    Typed tombstone CKRecords (moot_sync_deleted == 1) carry a decoded HLC
//    (the delete HLC from the engine's tombstone path). However, the snapshot
//    API purposefully EXCLUDES tombstone HLCs from the floor: the floor is a
//    lower bound on live record write time, not on delete time. Including delete
//    HLCs in a "live record floor" would mislead callers about what data is
//    currently live in the zone. Tombstones remove entries from the inventory.
//
// 3. RAW RECORD-ID DELETIONS (deletedRecordIDs):
//    CloudKit sends raw CKRecord.ID deletions for records deleted outside our
//    engine's typed-tombstone path. These carry NO HLC — CloudKit does not
//    provide per-deletion timestamps on the recordZoneChanges path. The snapshot
//    removes the corresponding entries from the live inventory by recordName
//    match; they cannot contribute to the HLC floor.
//
// 4. NO SIDE EFFECTS:
//    The snapshot API accepts only (zoneID, manifest, database). It has no
//    Storage parameter — there is no way to call it and accidentally trigger
//    an apply path. Every access goes through the injected database only.
//
// ENGINE DATABASE HANDLE:
//    CKContainer(identifier:) is a deterministic constructor: given the same
//    containerIdentifier string, every call returns a container that resolves
//    to the same server-side zone. CloudKitStateActor.database is set to
//    container.privateCloudDatabase during enable(). A consumer who needs to
//    issue snapshot reads against the same zone the engine uses can construct
//    CKContainer(identifier: containerIdentifier).privateCloudDatabase
//    independently — no split-brain risk because CKDatabase is stateless; all
//    state lives server-side in CloudKit. Therefore NO engine API is added.
//    The consumer's handle and the engine's handle address the same zone.
//    ZoneSnapshotTests.swift test (f) covers readback after a push. It does not
//    exercise a second container handle.
//
// Over 150 lines: takeZoneSnapshot (157 lines with its doc) stays beside this header, whose contract it cites.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - takeZoneSnapshot

/// Take a complete, paginated, read-only snapshot of a CloudKit zone.
///
/// Iterates `database.fetchZoneChanges` from `nil` token (zone history start)
/// until `moreComing == false`, accumulating the full live inventory, per-record
/// HLCs, and the max HLC floor. No Storage is touched; no records are applied.
///
/// - Parameters:
///   - zoneID: The CloudKit zone to snapshot.
///   - manifest: Manifest binding — `hlcWireRepresentation` drives the decode
///     path; `schemaVersion` is echoed in the result. No tables are accessed.
///   - database: Injectable database seam. Provide a fake in tests; production
///     callers can use `CKContainer(identifier: containerIdentifier).privateCloudDatabase`
///     (deterministic, same zone as the engine's own database — no engine API
///     is needed; see ZoneSnapshot.swift header for the full judgment).
///
/// - Returns: A `ZoneSnapshotResult` with the full live inventory, per-record
///   HLCs, HLC floor, and echoed zone/schema binding.
///
/// - Throws: `ZoneSnapshotError.decodeFailure` if any modified record fails
///   representation-aware decode. Transport errors from `fetchZoneChanges`
///   propagate as-is.
public func takeZoneSnapshot(
    zoneID: CKRecordZone.ID,
    manifest: SyncManifest,
    database: any CloudKitDatabaseProtocol
) async throws -> ZoneSnapshotResult {
    let representation = manifest.hlcWireRepresentation

    // MANIFEST-SCOPING RULE — why this is the correct approach:
    //
    // A real CloudKit zone contains records written by multiple sub-systems that
    // share the zone to avoid creating additional CloudKit quota buckets. The
    // application data rows (owned by this manifest) co-exist with:
    //   - Device-slot registry rows  (SlotRecordMapping.recordType = "ck_device_slot")
    //   - SecretSync records         (e.g. "SSDeviceCredentialV1", "SSScopeHeadV1")
    //   - Any future zone inhabitant added by another sub-system
    //
    // CKRecordMapping.decode() requires the moot_sync_hlc sync-metadata field,
    // which only manifest-owned application rows carry. Attempting to decode a
    // slot registry record or a SecretSync record via CKRecordMapping would throw
    // SyncError.decodingFailure — not because those records are corrupt, but because
    // they are structurally different records that do not speak the ConvergenceKit
    // wire format.
    //
    // The truthful solution is a positive allow-list: compute the exact set of
    // CKRecord.recordType strings this manifest owns (kitID + "_" + tableName for
    // each synced table), then restrict decode and inventory to that set. Records
    // outside the set are EXCLUDED-AND-COUNTED — counted because silent exclusion
    // would hide zone contents; counted without error because foreign rows are
    // expected and legitimate. A new zone inhabitant needs no change here.
    let manifestRecordTypes: Set<String> = Set(
        manifest.tables.map { CKRecordMapping.recordType(kitID: manifest.kitID, table: $0.name) }
    )

    // Accumulate live inventory and per-record HLCs across all pages.
    var inventory: Set<ZoneRecordIdentity> = []
    var recordHLCs: [String: HLC] = [:]
    var token: CKServerChangeToken? = nil
    // Running count of records excluded because their type is not in the manifest.
    // Accumulated across all pages; callers inspect this to see that the zone
    // contains non-manifest inhabitants without those rows corrupting the inventory.
    var nonManifestRecordCount = 0

    // Pagination loop: issue fetchZoneChanges until moreComing == false.
    // On each iteration, pass the previous page's changeToken to request the next
    // page. The loop terminates when the protocol reports moreComing = false,
    // which is the default for single-shot fakes and the real CKDatabase signal
    // for the final page of a multi-page zone.
    repeat {
        let changes = try await database.fetchZoneChanges(inZoneWith: zoneID, since: token)

        // Process modified records. Apply the manifest-scoping gate before decode:
        // only records whose recordType is in the manifest's table set are inventory
        // candidates. Everything else is a non-manifest zone inhabitant.
        for record in changes.modifiedRecords {

            // Manifest-scoping gate: check whether this record belongs to one of
            // the manifest's synced tables before attempting CKRecordMapping.decode.
            //
            // If NOT in the manifest's table set: the record is from another
            // sub-system (slot registry, SecretSync, etc.). It cannot and must not
            // be decoded via CKRecordMapping. Count it and move on.
            //
            // If IN the manifest's table set: decode normally. A decode failure on
            // a manifest-typed record IS a real error (wrong representation, corrupt
            // HLC field, or manifest/zone mismatch) and must surface loudly.
            guard manifestRecordTypes.contains(record.recordType) else {
                nonManifestRecordCount += 1
                continue
            }

            let decoded: DecodedRecord
            do {
                decoded = try CKRecordMapping.decode(record, representation: representation)
            } catch {
                // Manifest-typed record that fails decode: this is a genuine protocol
                // violation — wrong representation, corrupt moot_sync_hlc, or schema
                // mismatch. Do NOT swallow. Surface loudly so the caller can treat it
                // as an operational error rather than a mystery empty inventory.
                throw ZoneSnapshotError.decodeFailure(
                    recordName: record.recordID.recordName,
                    underlying: error
                )
            }

            let identity = ZoneRecordIdentity(
                recordType: record.recordType,
                recordName: record.recordID.recordName
            )

            if decoded.isTombstone {
                // Typed tombstone (moot_sync_deleted == 1): remove from live inventory.
                // The tombstone HLC (decoded.hlc) is available but is intentionally
                // EXCLUDED from the floor — the floor covers live record write times
                // only, not delete times. Including delete HLCs would mislead callers
                // about the current live state of the zone.
                inventory.remove(identity)
                recordHLCs.removeValue(forKey: record.recordID.recordName)
            } else {
                inventory.insert(identity)
                recordHLCs[record.recordID.recordName] = decoded.hlc
            }
        }

        // Process raw CKRecord.ID deletions (deletedRecordIDs).
        // These are deletions made outside the engine's typed-tombstone path.
        // They carry NO HLC (CloudKit does not provide
        // per-deletion timestamps on the recordZoneChanges path). We remove the
        // matching inventory entries by recordName; no HLC contribution is possible.
        for deletedID in changes.deletedRecordIDs {
            // Remove any inventory entry whose recordName matches, regardless of
            // record type (we have no type information from a raw ID deletion).
            inventory = inventory.filter { $0.recordName != deletedID.recordName }
            recordHLCs.removeValue(forKey: deletedID.recordName)
        }

        // Advance the page cursor. The next fetch will start from this token.
        token = changes.changeToken

        // Stop when the protocol signals there are no more pages.
        if !changes.moreComing { break }
    } while true

    // Compute the max HLC floor over all live records using HLC's Comparable impl
    // (lexicographic on physicalTime, logicalCount, nodeID per SubstrateTypes/HLC.swift).
    // HLC.zero is the identity for max — an empty inventory returns HLC.zero.
    let hlcFloor = recordHLCs.values.max() ?? .zero

    return ZoneSnapshotResult(
        inventory: inventory,
        recordHLCs: recordHLCs,
        hlcFloor: hlcFloor,
        zoneID: zoneID,
        schemaVersion: manifest.schemaVersion,
        nonManifestRecordCount: nonManifestRecordCount
    )
}
