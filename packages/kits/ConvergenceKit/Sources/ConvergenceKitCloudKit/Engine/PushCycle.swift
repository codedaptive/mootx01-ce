// PushCycle.swift
//
// Outbound push path for CloudKitStateActor. Waits out any pending retry-after
// floor, pulls, fences the epoch, then encodes pending local changes into
// CKRecords and sends them to the private CloudKit database via the injectable
// CloudKitDatabaseProtocol seam.
//
// PUSH LIFECYCLE:
// Floor wait, only when a floor is pending: sleep pendingPushFloorMs on
//    _pushSleep before the pull and before any CloudKit call, then clear the
//    floor unless a newer one was stored during the wait. A disable during the
//    wait makes this push throw notEnabled, even if the engine is re-enabled
//    before the wait ends.
// 0. pull(): runs before anything is sent, so the outbox is judged against
//    what the cloud holds (last-changed-wins by the clock, both directions).
//    The pull cancels outbox entries it beat.
// 1. EpochFence.heartbeat() verifies (slot, epoch) is still current and
//    updates last_active_hlc. MUST run BEFORE reading the outbox so that
//    a reenrollRequired event (slot was evicted while we were away) can
//    trigger remintAll on the outbox BEFORE any stale-nodeID records
//    reach the wire.
// 2. If reenrollRequired is thrown: call actor.reenroll() (re-claim slot,
//    remint outbox HLCs, update identity) and retry from the batch read.
//    Only one re-enrollment is attempted per push cycle to avoid loops.
// 3. Read the outbox batch without consuming it. Entries survive a transport
//    failure.
// 4. Encode and send via database.modifyRecords.
// 5. Per-record push results: each record's result is classified via
//    CKErrorClass.classify and the outbox is updated via PushResults.process.
//    Confirmed entries are removed, retryable entries have their retry_count
//    incremented, permanently failed entries are parked. Only truly accepted
//    records count in the SyncReceipt (B-2). The outcome's retry-after floor,
//    when present, replaces pendingPushFloorMs as the pending floor the next
//    push waits out.
//
// Over 150 lines: one function, `push`, kept whole (a conversion makes no logic edit).

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

// MARK: - Push

extension CloudKitStateActor {

    /// Wait any pending retry-after floor, then pull, fence the epoch and send the outbox.
    /// A session ended by disable cannot resume after the wait, even if re-enabled.
    func push() async throws -> SyncReceipt {
        guard isEnabled, let manifest, let storage, let database else { throw SyncError.notEnabled }

        if let floorMs = pendingPushFloorMs {
            let generation = pendingPushFloorGeneration
            let sessionGeneration = pushSessionGeneration
            // Wait the full duration before even the pull; no wall-clock read is needed.
            try await _pushSleep(.milliseconds(floorMs))
            // Re-enable must not revive a push holding the ended session's bindings.
            guard isEnabled, pushSessionGeneration == sessionGeneration else { throw SyncError.notEnabled }
            // Actor reentrancy may have stored a newer floor while this push waited.
            if pendingPushFloorGeneration == generation {
                pendingPushFloorMs = nil
            }
        }

        // Step 0: pull before push. The rule is last-changed-wins by the clock.
        // The save on the way out is a changed-keys write that CloudKit merges
        // without looking at clocks, so the outbox is judged against the cloud
        // only here, before anything is sent. The pull applies every newer remote
        // write and cancels the outbox entries it beat
        // (`OutboxStore.deleteMatchingOlderThan`). What is left is newer than the
        // cloud and may go. A push that cannot pull does not push, because
        // sending blind is the stale overwrite this prevents.
        //
        // Known limit, accepted by ruling (2026-09-17): a remote write that lands
        // in the cloud between this pull and the save is not compared with the
        // outbox entry before the save. Closing that window needs a fetch, compare
        // and conditional save per record. The window is accepted: one person
        // changing the same record on two devices inside it is not expected, and
        // the per-record round trip on every push costs more than that case.
        _ = try await pull()

        let zoneID = CKRecordZone.ID(zoneName: manifest.zoneIdentifier, ownerName: CKCurrentUserDefaultName)

        // Step 1: Epoch fence — verify (slot, epoch) is still current and heartbeat.
        //
        // Must run BEFORE reading the outbox batch. If this device was evicted while
        // inactive, the outbox entries carry an old nodeID. Sending them would produce
        // HLC collisions that different replicas resolve differently (silent LWW
        // divergence). The fence detects the superseded epoch LOUDLY so re-enrollment
        // can remint the outbox before any records reach the wire.
        if let identity = currentIdentity {
            // Mint an HLC for the heartbeat's last_active_hlc field. A refused
            // mint aborts the push before the fence and before the batch is
            // read, so the refusal sends nothing and writes nothing to the outbox.
            let heartbeatHLC: HLC
            do {
                heartbeatHLC = try hlcGenerator.send(now: nowMillis())
            } catch HLCError.counterExhausted {
                throw SyncError.hlcCounterExhausted
            }
            do {
                try await EpochFence.heartbeat(
                    identity: identity,
                    currentHLC: heartbeatHLC,
                    database: database,
                    zoneID: zoneID
                )
            } catch SyncError.reenrollRequired(let slot, let staleEpoch, let currentEpoch) {
                logger.warning("push: epoch fence triggered re-enrollment (slot=\(slot) staleEpoch=\(staleEpoch) currentEpoch=\(currentEpoch))")
                // Re-enroll: re-claim slot, remint outbox HLCs under new nodeID, persist identity.
                try await reenroll(zoneID: zoneID)
                // Fall through to push with the re-minted outbox entries.
            }
            // Other errors (transportFailure) bubble up — push is aborted.
        }

        // Step 2: Read the batch without clearing it. Entries stay in the outbox until
        // the transport confirms each record. A process death or transport failure
        // before confirm leaves them for the next push cycle. Parked entries are
        // excluded by readBatch.
        let batch = try await OutboxStore.readBatch(from: storage)

        // Keep the entry identity with each save: legacy record IDs can collide
        // across application tables, but fences are scoped to (table, row key).
        var saved: [(record: CKRecord, entryID: UUID)] = []
        // Deletes are not sent as CKRecord.ID deletions: those carry no record type,
        // so the receiver would fan out to every non-pushOnly manifest table. Each
        // delete goes out as a tombstone CKRecord whose recordType (`kitID_tableName`)
        // names the table, and is saved with the upserts in one modifyRecords call.

        for entry in batch {
            guard let syncedTable = manifest.table(named: entry.tableName) else { continue }
            guard syncedTable.direction != .pullOnly else { continue }
            guard let rowKey = UUID(uuidString: entry.rowKey) else {
                logger.error("push: malformed row_key in outbox entry \(entry.id): \(entry.rowKey)")
                continue
            }

            // Recover the stored HLC from the outbox entry. It was minted when the
            // change was recorded (recordOutbound), not here, so the logical ordering
            // from capture is kept. After re-enrollment, remintAll replaced these with
            // new nodeID HLCs. Decoded from the full-width `hlcWireBytes`, not the
            // legacy packed `HLC(packed:)` form.
            guard let hlc = try? HLC(wireBytes: [UInt8](entry.hlcWireBytes)) else {
                logger.error("push: malformed hlcWireBytes for entry \(entry.id)")
                continue
            }

            switch entry.event {
            case .insert, .update:
                guard let valuesData = entry.valuesData else {
                    logger.error("push: missing values blob for \(entry.event.rawValue) entry \(entry.id)")
                    continue
                }
                let values: [String: TypedValue]
                do {
                    let valueMap = try SyncWireJSON.decode(SyncValueMap.self, from: valuesData)
                    values = valueMap.asTypedValues
                } catch {
                    logger.error("push: values decode failed for entry \(entry.id): \(error)")
                    continue
                }
                // Revalidate cached data against current local source access. A
                // denied export sends a body-free retraction, never cached fields.
                if let authorizer = manifest.outboundAuthorizer,
                   !(try await authorizer.permitsOutbound(table: entry.tableName, values: values)) {
                    let tombstone = CKRecordMapping.tombstoneRecord(
                        rowKey: rowKey, table: entry.tableName, kitID: manifest.kitID,
                        deleteHLC: hlc, schemaVersion: manifest.schemaVersion, zone: zoneID,
                        representation: manifest.hlcWireRepresentation, tableScopedRecordIDs: manifest.tableScopedRecordIDs)
                    saved.append((record: tombstone, entryID: entry.id))
                    continue
                }
                // Decode column HLC map for fieldLevelLWW outbox entries (B-8).
                // Nil when absent — non-fieldLevelLWW tables or entries written before v6.
                let columnHLCs: ColumnHLCMap?
                if let colData = entry.columnHLCsData {
                    columnHLCs = try? JSONDecoder().decode(ColumnHLCMap.self, from: colData)
                } else {
                    columnHLCs = nil
                }
                do {
                    let record = try CKRecordMapping.record(
                        from: values,
                        table: entry.tableName,
                        rowKey: rowKey,
                        hlc: hlc,
                        schemaVersion: manifest.schemaVersion,
                        kitID: manifest.kitID,
                        zone: zoneID,
                        columnHLCs: columnHLCs,
                        // Declared columns go through CKRecord.encryptedValues. An empty list
                        // (undeclared tables) keeps the wire format byte-identical.
                        encryptedColumns: manifest.encryptedContentColumns[entry.tableName] ?? [],
                        // Must match the zone's manifest declaration. Existing zones use
                        // .legacyPacked, which keeps the wire format byte-identical. Fulcrum
                        // v2 zones opt in to .fullWidthV2.
                        representation: manifest.hlcWireRepresentation,
                        tableScopedRecordIDs: manifest.tableScopedRecordIDs
                    )
                    // SecretSync control records have their own immutable staging
                    // and conditional head-CAS path. They must never enter this
                    // generic changedKeys/non-atomic batch even if a manifest
                    // table produces a colliding record type in the future.
                    guard SecretSyncCloudKitRecordType(rawValue: record.recordType) == nil else {
                        continue
                    }
                    saved.append((record: record, entryID: entry.id))
                } catch {
                    logger.error("push encode failed for entry \(entry.id): \(String(describing: error))")
                }
            case .delete:
                // Push a tombstone CKRecord, not a CKRecord.ID deletion. The typed record
                // (`kitID_tableName`) gives the pull path the table it routes by. The delete
                // HLC in `moot_sync_hlc` drives the receiver's LWW gate and is persisted as
                // the tombstone HLC in `_ck_sync_meta`. It is the outbox entry's capture-time
                // HLC, which keeps the ordering.
                let tombstone = CKRecordMapping.tombstoneRecord(
                    rowKey: rowKey,
                    table: entry.tableName,
                    kitID: manifest.kitID,
                    deleteHLC: hlc,
                    schemaVersion: manifest.schemaVersion,
                    zone: zoneID,
                    representation: manifest.hlcWireRepresentation,
                        tableScopedRecordIDs: manifest.tableScopedRecordIDs
                )
                saved.append((record: tombstone, entryID: entry.id))
            }
        }

        // Authorization may have suspended while an expunge committed. Check every
        // snapshot entry freshly, including retraction tombstones, before the handoff.
        let fencedIDs = try await OutboundFenceStore.removeFencedEntries(
            batch.map { (id: $0.id, tableName: $0.tableName, rowKey: $0.rowKey) },
            from: storage, sideTable: CKSideSchema.outboundFenceTable,
            outboxTable: CKSideSchema.outboxTable)
        saved.removeAll { fencedIDs.contains($0.entryID) }
        // Correlate only surviving saves with their outbox confirmations and retries.
        var recordToEntryID: [CKRecord.ID: UUID] = [:]
        for save in saved {
            recordToEntryID[save.record.recordID] = save.entryID
        }

        // Step 3: Send to CloudKit via the injectable database seam. Upserts and
        // tombstones both go as saves. With atomically: false, some records may
        // succeed and others fail, so the per-record results dictionary is the
        // source of truth.
        if !saved.isEmpty {
            let modifyResult: (saveResults: [CKRecord.ID: Result<CKRecord, Error>],
                               deleteResults: [CKRecord.ID: Result<Void, Error>])
            do {
                modifyResult = try await database.modifyRecords(
                    saving: saved.map(\.record),
                    deleting: [],
                    savePolicy: .changedKeys,
                    atomically: false
                )
            } catch {
                // A whole-call failure gives no per-record confirmation. Leave the
                // surviving entries for retry; fence purges already performed stand.
                throw SyncError.transportFailure(detail: "CKDatabase.modifyRecords: \(error)")
            }

            // Classify each per-record result via CKErrorClass.classify.
            let outcome = PushResults.process(
                saveResults: modifyResult.saveResults,
                recordToEntryID: recordToEntryID
            )
            if let floorMs = outcome.retryAfterFloorMs {
                pendingPushFloorMs = floorMs
                pendingPushFloorGeneration &+= 1
            }

            // Confirm accepted records (remove from outbox). Only truly-accepted
            // records count toward the receipt's pushed count (B-2).
            try await OutboxStore.confirm(ids: outcome.confirmedIDs, from: storage)

            // Park permanently-failed entries. is_parked = 1 excludes them from
            // future readBatch calls; they remain visible via parkedEntries.
            for id in outcome.parkedIDs {
                try? await OutboxStore.park(id: id, from: storage)
                logger.warning("push: entry \(id) parked (permanent failure)")
            }

            // Increment retry count for retryable and conflict failures.
            for id in outcome.retryIDs {
                try? await OutboxStore.incrementRetryCount(id: id, from: storage)
            }

            // A reclaim need is logged only. Zone re-creation and token reset are
            // not executed in this cycle.
            if let reclaim = outcome.reclaimNeeded {
                logger.warning("push: reclaim needed — \(String(describing: reclaim))")
            }

            let receipt = SyncReceipt(pushed: outcome.pushedCount, pulled: 0, conflicts: 0)
            lastPushAt = Date()
            emit(.pushCompleted(receipt: receipt))
            return receipt
        }

        // No records encoded: outbox was empty or all entries were filtered out.
        // Emit a zero receipt so subscribers know a push cycle completed.
        let receipt = SyncReceipt(pushed: 0, pulled: 0, conflicts: 0)
        lastPushAt = Date()
        emit(.pushCompleted(receipt: receipt))
        return receipt
    }
}
