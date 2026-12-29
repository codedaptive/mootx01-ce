// PullCycle.swift
//
// Inbound pull path for CloudKitStateActor. Fetches remote record
// changes and deletions from the private CloudKit database via the
// injectable CloudKitDatabaseProtocol seam and applies them through
// the conflict-policy switch in ApplyInbound.swift.
// Over 150 lines: one function, `pull`, kept whole (a conversion makes no logic edit).

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import PersistenceKit
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

// MARK: - Pull

extension CloudKitStateActor {

    func pull() async throws -> SyncReceipt {
        // One cycle instant stamps held records, the receipt and lastPullAt.
        let now = Date()
        guard isEnabled, let manifest, let storage, let database else { throw SyncError.notEnabled }
        let zoneID = CKRecordZone.ID(zoneName: manifest.zoneIdentifier, ownerName: CKCurrentUserDefaultName)

        // Fetch zone changes via the injectable database seam.
        //
        // database.fetchZoneChanges(inZoneWith:since:) returns a CloudKitZoneChanges
        // mirror type (constructible in tests, unlike CKDatabase.RecordZoneChanges
        // which has no public init). The real CKDatabase conformance translates
        // from recordZoneChanges(inZoneWith:since:) in the retroactive extension.
        var pulledRecords: [CKRecord] = []
        var deletedIDs: [CKRecord.ID] = []
        var newToken: CKServerChangeToken? = serverChangeToken

        do {
            let result = try await database.fetchZoneChanges(
                inZoneWith: zoneID,
                since: serverChangeToken
            )
            // CloudKitZoneChanges.modifiedRecords is a [CKRecord] direct list
            // (already unwrapped from the per-record Result in the CKDatabase
            // conformance). Only successful modification results are included.
            // Slot-registry and SecretSync records share the zone feed. They are
            // engine metadata, not application rows, so they never enter
            // CKRecordMapping.decode().
            pulledRecords = result.modifiedRecords.filter {
                $0.recordType != SlotRecordMapping.recordType
                    && SecretSyncCloudKitRecordType(rawValue: $0.recordType) == nil
            }

            // CloudKitZoneChanges.deletedRecordIDs mirrors CKDatabase.RecordZoneChanges
            // deletions as [CKRecord.ID]. These are external deletions. The engine's
            // own deletes go out as typed tombstone CKRecords (see PushCycle.swift).
            deletedIDs = result.deletedRecordIDs

            newToken = result.changeToken
        } catch let ckError as CKError where ckError.code == .changeTokenExpired {
            // The server has invalidated the token (zone history truncated or
            // token too old). Clear the persisted token and reset in-memory
            // state, then re-pull from scratch. Safe: applyInbound is idempotent
            // for duplicate inbound records under the whole-row policies
            // (remoteWins, localWins, appendOnly, lastWriterWinsByHLC).
            //
            // The guard on serverChangeToken != nil prevents infinite
            // recursion: if we had no token, changeTokenExpired is
            // unexpected and we surface it rather than looping.
            guard serverChangeToken != nil else {
                throw SyncError.transportFailure(detail: "changeTokenExpired on a nil token — unexpected: \(ckError)")
            }
            logger.info("changeTokenExpired for zone \(manifest.zoneIdentifier) — clearing token and re-pulling from scratch")
            try? await TokenStore.clear(zoneName: manifest.zoneIdentifier, storage: storage)
            serverChangeToken = nil
            return try await pull()
        } catch {
            throw SyncError.transportFailure(detail: "fetchZoneChanges: \(error)")
        }

        var appliedCount = 0
        var conflicts = 0
        // Count of records held in the skew queue this pull cycle.
        // Incremented for each future-schema record; never decremented.
        // Drives the SyncEvent.recordsHeldForMigration emit after the loop.
        var skewHeldCount = 0

        // Collect row keys per table for the post-apply integrity hook.
        // Tombstone records are deletions from the consumer's point of view,
        // so they land in deletedByTable even though they arrive through the
        // typed-record path rather than the legacy CKRecord.ID deletion path.
        var appliedByTable: [String: [UUID]] = [:]
        var deletedByTable: [String: [UUID]] = [:]

        // Batch pre-load _ck_sync_meta for the entire pulled batch.
        //
        // WHY: applyInbound's upsert gates (appendOnly with tombstones,
        // lastWriterWinsByHLC, fieldLevelLWW row grain) read the row's
        // _ck_sync_meta stamp; the lastWriterWinsByHLC tombstone arm reads it
        // inside its own transaction. The pre-load turns the gates' N reads into
        // one query plus N dictionary lookups.
        //
        // BatchPreload hands the map out only for a row's first record; a later
        // record reads fresh and sees the stamp or row an earlier record left, so
        // under the HLC-gated policies a stale upsert cannot resurrect a row
        // deleted earlier in the batch (remoteWins has no gate). Cost: at most one
        // primary-key read of _ck_sync_meta per repeated row, and only for a
        // policy whose gate reads it.
        //
        // Decode is attempted with `try?` here (not counted as a conflict) because
        // any records that fail to decode will be counted as conflicts in the main
        // loop below where the error is properly classified.
        let batchKeys: [(table: String, rowKey: UUID)] = pulledRecords.compactMap { record in
            guard let decoded = try? CKRecordMapping.decode(
                record,
                representation: manifest.hlcWireRepresentation
            ) else { return nil }
            return (table: decoded.table, rowKey: decoded.rowKey)
        }
        // Keyed on arrival at applyInbound, so a record that threw is never
        // assumed to have left no write behind.
        var preload = BatchPreload(try? await readSyncHLCs(batch: batchKeys, storage: storage))

        for record in pulledRecords {
            // What the refusal line names if this record is refused: a fixed
            // placeholder until it decodes (the CloudKit record type and name are
            // the sender's strings), then its table (by length only when the
            // manifest does not declare it) and parsed row key. Each step sets
            // the reason before it can throw.
            var refusedTable = "<undecoded>", refusedKey = "<undecoded>"
            var refusal = "undecodable"
            do {
                // Representation-aware decode: use the zone's declared HLC wire format.
                // Fails closed on mixed representation (legacyPacked zone receives fullWidthV2
                // record, or vice versa) — SyncError.decodingFailure counted as conflict below.
                let decoded = try CKRecordMapping.decode(
                    record,
                    representation: manifest.hlcWireRepresentation
                )
                refusedTable = InboundRefusalLog.tableLabel(decoded.table,
                                                            declared: manifest.table(named: decoded.table) != nil)
                refusedKey = decoded.rowKey.uuidString.lowercased()
                refusal = "kit mismatch"
                guard decoded.kitID == manifest.kitID else {
                    throw SyncError.kitMismatch(expected: manifest.kitID, received: decoded.kitID)
                }
                // Schema-skew split:
                //
                // Future-schema (sender on newer schema than receiver):
                //   Enqueue in _ck_pending_skew. NOT a conflict — the record is valid
                //   and will be replayed on enable() after the receiver's schema updates.
                //   `continue` advances to the next record without applying or counting
                //   this record toward appliedCount.
                //
                // Downgrade-apply (sender on older schema than receiver):
                //   WHY reject: applying an older-schema record could overwrite newer-schema
                //   columns with missing-field defaults, silently corrupting data. The sender
                //   writes again after it updates; that later write carries the current schema. Count as conflict.
                if decoded.schemaVersion > manifest.schemaVersion {
                    refusal = "schema-skew hold failed"
                    let syncRecord = decoded.asSyncRecord()
                    try await PendingSkewQueue.enqueue(
                        syncRecord,
                        to: storage,
                        sideTable: CKSideSchema.pendingSkewTable,
                        now: now
                    )
                    skewHeldCount += 1
                    continue
                } else if decoded.schemaVersion < manifest.schemaVersion {
                    refusal = "older schema"
                    throw SyncError.schemaMismatch(
                        expected: manifest.schemaVersion,
                        received: decoded.schemaVersion
                    )
                }
                // decoded.schemaVersion == manifest.schemaVersion — normal apply path.
                refusal = "unknown table"
                guard let syncedTable = manifest.table(named: decoded.table) else {
                    throw SyncError.unsupportedTable(name: decoded.table)
                }
                guard syncedTable.direction != .pushOnly else { continue }

                refusal = "apply refused"
                try await applyInbound(decoded, syncedTable: syncedTable, storage: storage,
                                       preloadedSyncHLCs: preload.stamps(table: decoded.table,
                                                                         rowKey: decoded.rowKey))
                appliedCount += 1
                if decoded.isTombstone {
                    deletedByTable[decoded.table, default: []].append(decoded.rowKey)
                } else {
                    appliedByTable[decoded.table, default: []].append(decoded.rowKey)
                }
            } catch let failure as CloudKitInboundPurgeFailure {
                // The apply rolled back with its required purge. Leave the cursor
                // untouched so the winning record is offered again on the next pull.
                throw SyncError.transportFailure(
                    detail: "inbound older-than outbox purge: \(failure.underlyingError)")
            } catch {
                // One line per refused record, table and key only: the error's
                // text can carry the peer's values (a type mismatch names what
                // was sent), so it is not logged.
                InboundRefusalLog.write(table: refusedTable, key: refusedKey, reason: refusal, to: logger)
                conflicts += 1
            }
        }

        // Emit recordsHeldForMigration when at least one future-schema record
        // was enqueued this cycle. Subscribers can use this to surface a
        // "waiting for app update" indicator in the UI.
        if skewHeldCount > 0 {
            emit(.recordsHeldForMigration(count: skewHeldCount))
        }

        // CKRecord.ID deletions come from a record deleted outside this engine
        // (CloudKit Dashboard or iCloud.com, for example). The engine's own deletes
        // arrive as typed tombstone CKRecords in `pulledRecords` above, with table
        // routing. This path is a best-effort fallback for external deletions only.
        //
        // WHY we keep it: silently ignoring external deletions would leave ghost rows.
        // WHY we skip the HLC gate here: no HLC is available from CKRecord.ID.
        // The fan-out to all tables is accepted because only external deletions reach
        // this path; our own deletes never do.
        for recordID in deletedIDs {
            for syncedTable in manifest.tables where syncedTable.direction != .pushOnly {
                guard let rowKey = CKRecordMapping.rowKey(recordName: recordID.recordName,
                    table: syncedTable.name, kitID: manifest.kitID) else { continue }
                let predicate = SyncRowIdentity.predicate(table: syncedTable.name, column: syncedTable.primaryKeyColumn, rowKey: rowKey)
                // Use deleteSync so the emitted TableChange carries origin: .syncApply,
                // preventing the deletion from re-entering the outbox (I-10). A
                // refused delete (LocusKit's S-3 seam refuses an erase of a drawer
                // this device holds as ever accepted) or a
                // failed one is counted as a conflict and logged by table and key
                // only; the fan-out goes on to the next table.
                // One transaction, so a wrapper that splits the delete per
                // matched row (GLK's DerivationSyncStorage) commits all of it or
                // none, as in the tombstone arms.
                do {
                    try await storage.transaction(isolation: .serializable) { txn in
                        _ = try await txn.rowStore.deleteSync(table: syncedTable.name, where: predicate)
                    }
                } catch {
                    InboundRefusalLog.write(
                        table: InboundRefusalLog.tableLabel(syncedTable.name, declared: true),
                        key: rowKey.uuidString.lowercased(), reason: "delete refused", to: logger)
                    conflicts += 1
                    continue
                }
                // Track for post-apply hook: legacy deletions attributed per-table.
                deletedByTable[syncedTable.name, default: []].append(rowKey)
            }
            appliedCount += 1
        }

        // Post-apply boundaries: the integrity hook remains a non-fatal repair
        // seam. The commit barrier is a must-succeed semantic boundary and runs
        // before cursor persistence; a throw leaves the cursor uncommitted so
        // the already-applied, idempotent batch is offered again.
        if appliedCount > 0 {
            let batch = AppliedBatch(
                storage: storage,
                appliedByTable: appliedByTable,
                deletedByTable: deletedByTable
            )
            conflicts += await invokeIntegrityHook(manifest.postApplyIntegrityHook, batch: batch)
            try await manifest.postApplyCommitBarrier?(batch)
        }

        await _willCommitPullCursor?()
        serverChangeToken = newToken
        // Persist the updated token so the next process launch resumes from
        // here rather than re-pulling the full zone. A save failure is
        // non-fatal — the pull succeeded; worst case is a redundant full-zone
        // pull on next launch.
        if let token = newToken {
            try? await TokenStore.save(token: token, zoneName: manifest.zoneIdentifier, storage: storage)
        }
        let receipt = SyncReceipt(pushed: 0, pulled: appliedCount, conflicts: conflicts, timestamp: now)
        lastPullAt = now
        if appliedCount > 0 {
            emit(.remoteChangesApplied(count: appliedCount))
        }
        return receipt
    }
}
