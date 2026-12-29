// CloudKitStateActor+Enable.swift
//
// `enable(manifest:storage:)`: zone setup, side tables, skew-queue replay, slot
// claim and identity, drain debouncer and table observers.
// Over 150 lines: one function, `enable`, kept whole (a conversion makes no logic edit).

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

extension CloudKitStateActor {
    func enable(manifest: SyncManifest, storage: any Storage) async throws {
        if isEnabled { throw SyncError.alreadyEnabled }
        self.manifest = manifest
        // Validate encrypted column declarations before any zone setup or push occurs.
        // Rejects _ck_* registry tables and moot_sync_* reserved columns.
        try manifest.validateEncryptedColumns()
        self.storage = storage

        // Resolve the database seam. Tests inject a fake via _testDatabase before
        // calling enable(); production code leaves _testDatabase nil and resolves
        // the container's private database at enable-time. CKDatabase conforms to
        // CloudKitDatabaseProtocol via the extension in
        // Transport/CloudKitDatabaseProtocol.swift.
        let db = _testDatabase ?? container.privateCloudDatabase
        self.database = db

        // Setup zone in private database.
        let zoneID = CKRecordZone.ID(zoneName: manifest.zoneIdentifier, ownerName: CKCurrentUserDefaultName)
        let zone = CKRecordZone(zoneID: zoneID)
        do {
            _ = try await db.modifyRecordZones(saving: [zone], deleting: [])
        } catch {
            // Zone might already exist; that's fine.
            logger.info("zone setup (may already exist): \(String(describing: error))")
        }

        if let secretSyncDigester {
            // Both SecretSync zones must exist before either actor is exposed.
            // Partial success is unusable because one immutable graph spans the
            // control and payload zones, so validate the exact result set.
            do {
                let zones = SecretSyncCloudKitZones.recordZones
                let result = try await db.modifyRecordZones(
                    saving: zones,
                    deleting: []
                )
                let expected = Set(zones.map(\.zoneID))
                guard Set(result.saveResults.keys) == expected,
                      result.deleteResults.isEmpty,
                      result.saveResults.values.allSatisfy({ outcome in
                          if case .success = outcome { return true }
                          return false
                      }) else {
                    throw SyncError.transportFailure(
                        detail: "SecretSync zone setup failed"
                    )
                }
            } catch {
                throw SyncError.transportFailure(
                    detail: "SecretSync zone setup failed"
                )
            }
            self._secretSyncPolicyStore = SecretSyncCloudKitPolicyStore(
                database: db,
                digester: secretSyncDigester
            )
            self._secretSyncFreshnessTransport = SecretSyncFreshnessTransport(
                database: db
            )
        }

        do {
            try await CKSideSchema.ensure(storage: storage)
        } catch {
            throw SyncError.schemaUpgradeRefusal(error, context: "ensure CloudKit side schema") ?? error
        }

        // Schema-skew replay.
        //
        // The _ck_pending_skew table holds records from previous pull cycles
        // where the sender was on a newer schema than the receiver. Now that
        // enable() has been called with a (potentially updated) manifest, replay
        // any records whose schema_version equals the current manifest version.
        //
        // Echo suppression is active by construction: the observer tasks are
        // not yet started (see below), so replay writes via applyInbound
        // (upsertSync / deleteSync) cannot re-enter the outbox (I-10).
        //
        // The replay path runs the same post-apply boundaries as PullCycle.
        // WHY: a held record skipped the pull cycle's boundaries by design
        // (it was never applied, so it never counted toward that batch). If
        // replay applied it without them, a writer on a newer schema could
        // route rows around the consumer's must-succeed commit barrier just
        // by waiting for the receiver to upgrade. The barrier therefore runs
        // over the replayed batch BEFORE the queue entries are deleted; the
        // queue entry is the replay path's cursor, exactly as the change
        // token is the pull path's cursor.
        let skewReady = try await SkewReplay.drainReady(
            currentVersion: manifest.schemaVersion,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        if !skewReady.isEmpty {
            logger.info("skew-queue replay: \(skewReady.count) held record(s) ready for schema v\(manifest.schemaVersion)")
            var replayedIDs: [UUID] = []
            var droppedIDs: [UUID] = []
            // Row keys per table for the post-apply boundaries, shaped exactly
            // like PullCycle's batch: tombstones are deletions from the
            // consumer's point of view and land in deletedByTable.
            var appliedByTable: [String: [UUID]] = [:]
            var deletedByTable: [String: [UUID]] = [:]
            for (id, record) in skewReady {
                guard let syncedTable = manifest.table(named: record.table) else { continue }
                guard syncedTable.direction != .pushOnly else { continue }
                do {
                    let decoded = record.asDecodedRecord()
                    try await applyInbound(decoded, syncedTable: syncedTable, storage: storage)
                    replayedIDs.append(id)
                    if decoded.isTombstone {
                        deletedByTable[decoded.table, default: []].append(decoded.rowKey)
                    } else {
                        appliedByTable[decoded.table, default: []].append(decoded.rowKey)
                    }
                } catch {
                    logger.warning("skew replay failed for \(record.table)/\(record.rowKey): \(String(describing: error))")
                    // A held record whose applying write the storage refused
                    // (`StorageError.constraintViolation`; reads are rethrown as
                    // `transportFailure`, see `isStorageRefusal`), tombstone or
                    // upsert, on any table, is dropped from the queue: a refusal
                    // gives the same answer on every enable, and a refused record
                    // left queued keeps its content on disk. Any other failure,
                    // a failed read included, stays queued for the next enable.
                    if Self.isStorageRefusal(error) { droppedIDs.append(id) }
                }
            }
            if !replayedIDs.isEmpty {
                let batch = AppliedBatch(
                    storage: storage,
                    appliedByTable: appliedByTable,
                    deletedByTable: deletedByTable
                )
                // The integrity hook stays non-fatal here as on the pull path.
                // enable() has no SyncReceipt to carry the conflict count, so
                // a hook failure is surfaced through the log instead.
                if await invokeIntegrityHook(manifest.postApplyIntegrityHook, batch: batch) > 0 {
                    logger.warning("skew-queue replay: post-apply integrity hook failed for \(replayedIDs.count) replayed record(s)")
                }
                // Must-succeed boundary. A throw leaves every queue entry in
                // place and fails enable() closed: the rows are already applied
                // (idempotently) and are offered to the barrier again on the
                // next enable(), matching the pull path's uncommitted-cursor
                // contract.
                do {
                    try await manifest.postApplyCommitBarrier?(batch)
                } catch {
                    logger.error("skew-queue replay: commit barrier refused \(replayedIDs.count) replayed record(s); queue entries retained: \(String(describing: error))")
                    throw error
                }
            }
            try await SkewReplay.deleteApplied(
                ids: replayedIDs + droppedIDs,
                from: storage,
                sideTable: CKSideSchema.pendingSkewTable
            )
            logger.info("skew-queue replay: applied \(replayedIDs.count)/\(skewReady.count) records, dropped \(droppedIDs.count) refused record(s)")
        }
        // Emit recordsHeldForMigration for any records remaining in the queue
        // (i.e. records whose schemaVersion is still newer than this manifest).
        let skewStillHeld = try await SkewReplay.countHeld(
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        if skewStillHeld > 0 {
            emit(.recordsHeldForMigration(count: skewStillHeld))
        }

        // Read outbox leftovers from a previous process life. After identity
        // recovery and observer setup, a nonempty snapshot arms the debouncer
        // so a push does not have to wait for a new local write.
        let leftovers = try await OutboxStore.drainLeftovers(from: storage)
        if !leftovers.isEmpty {
            logger.info("outbox: \(leftovers.count) leftover entries from previous session")
        }

        // Restore the persisted server change token so the first pull resumes
        // from where the previous process left off rather than re-pulling the
        // entire zone. The _ck_change_token table is guaranteed to exist
        // by the CKSideSchema.ensure call above.
        serverChangeToken = try await TokenStore.load(zoneName: manifest.zoneIdentifier, storage: storage)

        // Load or mint this device's persistent sync identity.
        //
        // DeviceIdentityStore persists (deviceUUID, slot, epoch) in the
        // `_ck_device_identity` side table. A stable stored identity reduces
        // unnecessary slot changes across process restarts: we pass the stored slot
        // as `preferredSlot` to SlotClaimOperation so it is reclaimed if still free.
        try await DeviceIdentityStore.ensureSchema(storage: storage)
        let iStore = DeviceIdentityStore(storage: storage)
        self.identityStore = iStore
        let storedIdentity = try await iStore.load()

        // Claim a slot in the shared CloudKit registry via CAS.
        //
        // SlotClaimOperation fetches all 15 slot records, runs SlotTable.claimSlot(),
        // and performs a conditional CloudKit save with .ifServerRecordUnchanged to
        // atomically claim the slot against all concurrently enrolling devices.
        // On CAS race loss it retries with jittered exponential backoff.
        let deviceUUID = storedIdentity?.deviceUUID ?? UUID()
        let preferredSlot = storedIdentity?.slot

        let claimOp = SlotClaimOperation(
            database: db,
            zoneID: zoneID,
            deviceUUID: deviceUUID
        )
        let claimedSlot: DeviceSlot
        do {
            claimedSlot = try await claimOp.claim(preferring: preferredSlot)
        } catch let err as SyncError {
            throw err
        }

        let confirmedIdentity = DeviceIdentity(
            deviceUUID: claimedSlot.deviceUUID,
            slot: claimedSlot.slot,
            epoch: claimedSlot.epoch,
            claimedAt: claimedSlot.claimedAt
        )
        // A different slot or higher epoch supersedes the stored identity, even
        // when the authoritative claim reuses this device's UUID and slot.
        let newNodeID = Int32(claimedSlot.slot)
        if let storedIdentity,
           storedIdentity.slot != claimedSlot.slot || storedIdentity.epoch < claimedSlot.epoch {
            logger.info("slot identity superseded \(storedIdentity.slot)/\(storedIdentity.epoch) → \(claimedSlot.slot)/\(claimedSlot.epoch): re-minting pending outbox entries")
            try await OutboxStore.remintAll(from: storage, newNodeID: newNodeID, nowMillis: nowMillis())
        }

        // Save only after every remint succeeds so a failed or partial remint
        // leaves the supersession detectable on the next enable.
        try await iStore.save(confirmedIdentity)
        self.currentIdentity = confirmedIdentity

        // Set the HLC generator to the confirmed slot's nodeID.
        hlcGenerator = HLCGenerator(nodeID: newNodeID)

        // Create the drain debouncer (B-11).
        //
        // The trigger calls push() to flush the outbox after write activity
        // quiets. A per-record retry-after floor is waited inside push(), before
        // any CloudKit call. On transport failure, the debouncer re-arms with a
        // backoff delay to prevent hot-looping on network errors.
        //
        // Interaction with RetryPolicy: delay(forAttempt: 0) returns
        // ~1 s with ±20% jitter — the single-step "wait a moment, retry" path
        // for transient blips. The poll scheduler (AdaptivePollScheduler)
        // manages the multi-step retry arc for persistent failures.
        let retryPolicy = RetryPolicy.default
        self.drainDebouncer = OutboxDrainDebouncer(
            coalescingWindow: OutboxDrainDebouncer.Constants.coalescingWindow,
            maxLatency: OutboxDrainDebouncer.Constants.maxLatency,
            sleep: _drainSleep,
            trigger: { [weak self] in
                guard let self else { return }
                do {
                    _ = try await self.push()
                } catch SyncError.transportFailure(let detail) {
                    // Re-arm with backoff so the next attempt is delayed rather
                    // than immediate. Without backoff, a broken network would cause
                    // the debouncer to fire on each subsequent write and hammer
                    // CloudKit with failing push attempts — a hot loop. The
                    // coalescingWindow (2 s) already de-dupes writes; this backoff
                    // adds a further wait before the retry attempt.
                    logger.warning("debouncer: push transport failure, backing off: \(detail)")
                    let backoff = retryPolicy.delay(forAttempt: 0)
                    try? await Task.sleep(for: .seconds(backoff))
                    await self.drainDebouncer?.arm()
                } catch SyncError.notEnabled {
                    // Engine disabled while trigger was in flight — expected; no-op.
                    ()
                } catch {
                    logger.error("debouncer: push error: \(String(describing: error))")
                }
            }
        )

        // Start observing each declared table that is not pull-only.
        for table in manifest.tables where table.direction != .pullOnly {
            let stream = storage.observer.observe(table: table.name, events: [.insert, .update, .delete])
            let task = Task { [weak self] in
                for await change in stream {
                    await self?.recordOutbound(change)
                }
            }
            observerTasks.append(task)
        }

        isEnabled = true

        // If there were leftover outbox entries from a previous session, arm the
        // debouncer so they are pushed shortly after enable() returns — without
        // requiring the host app to call push() manually (B-11).
        if !leftovers.isEmpty {
            await drainDebouncer?.arm()
        }
    }
}
