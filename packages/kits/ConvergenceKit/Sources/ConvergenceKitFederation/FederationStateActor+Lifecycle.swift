// FederationStateActor+Lifecycle.swift
//
// FederationStateActor's enable and disable.

import Foundation
import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    func enable(manifest: SyncManifest, storage: any Storage, relay: any Relay) async throws {
        if isEnabled { throw SyncError.alreadyEnabled }
        // A new enable resets the cached CloudKit side-declaration state, before
        // skew replay below can apply a tombstone; the first tombstone after it
        // probes afresh.
        cloudKitOutboxGeneration &+= 1
        cloudKitOutboxAttachment = .unprobed
        let generation = cloudKitOutboxGeneration
        do {
            try await Self.ensureFedSyncMetaTable(storage: storage)
        } catch {
            throw SyncError.schemaUpgradeRefusal(error, context: "ensure _fed_sync_meta") ?? error
        }

        // Persistent estate identity (I-8); needs _fed_identity from above.
        try await loadOrMintIdentity(storage: storage)

        // The engine takes `manifest`, `storage` and `relay` here, once the
        // side declaration is registered and the persisted identity replaces
        // the placeholder. Every await below can let a pairing call run on
        // this actor (reentrancy); with the handle set, that pairing persists
        // to `_fed_peers` and signs with the estate identity. Taking it before
        // the identity load would let a pairing in that window sign with the
        // placeholder key. Any later failure clears all three again, so a
        // failed enable keeps no storage handle and a pairing afterwards stays
        // in memory. push and pull stay gated on `isEnabled`, set last.
        self.manifest = manifest
        self.storage = storage
        self.relay = relay
        do {
            // Entries left by a prior process are only counted; push() delivers them.
            let leftoverCount = (try? await FedOutboxStore.count(
                from: storage, table: Self.fedOutboxTable)) ?? 0
            if leftoverCount > 0 {
                logger.info("federation: \(leftoverCount) durable outbox entry(ies) survived from prior process — next push() will deliver them")
            }

            // Needs localIdentity and _fed_peers, so it runs after both steps above.
            try await reloadPeers(storage: storage)

            // Schema-skew replay: apply held records whose schema_version matches
            // the active manifest. Observer tasks have not started, so these writes
            // cannot re-enter the outbox (I-10).
            let skewReady = try await SkewReplay.drainReady(
                currentVersion: manifest.schemaVersion,
                from: storage,
                sideTable: Self.fedPendingSkewTable
            )
            if !skewReady.isEmpty {
                logger.info("fed skew-queue replay: \(skewReady.count) held record(s) ready for schema v\(manifest.schemaVersion)")
                var replayedIDs: [UUID] = []
                for (id, record) in skewReady {
                    guard let syncedTable = manifest.table(named: record.table) else { continue }
                    guard syncedTable.direction != .pushOnly else { continue }
                    do {
                        try await applyInbound(record, syncedTable: syncedTable, storage: storage,
                                               cloudKitOutboxGeneration: generation)
                        replayedIDs.append(id)
                    } catch {
                        logger.warning("fed skew replay failed for \(record.table)/\(record.rowKey): \(String(describing: error))")
                        // A `StorageError.constraintViolation` out of applyInbound
                        // is the storage refusing the write that applies the
                        // record: applyInbound rethrows every read it makes
                        // before that write as `SyncError.transportFailure`
                        // (`InboundApplyRead`). A refusal gives the same answer
                        // on every enable, and leaving it queued keeps its
                        // content on disk, so it is dropped. Any other failure,
                        // a failed read included, stays queued for the next enable.
                        if case StorageError.constraintViolation? = error as? StorageError {
                            replayedIDs.append(id)
                        }
                    }
                }
                try await SkewReplay.deleteApplied(
                    ids: replayedIDs,
                    from: storage,
                    sideTable: Self.fedPendingSkewTable
                )
                logger.info("fed skew-queue replay: settled \(replayedIDs.count)/\(skewReady.count) records (applied, or dropped as refused by the storage)")
            }
            let skewStillHeld = try await SkewReplay.countHeld(
                from: storage,
                sideTable: Self.fedPendingSkewTable
            )
            if skewStillHeld > 0 {
                emit(.recordsHeldForMigration(count: skewStillHeld))
            }
        } catch {
            self.manifest = nil
            self.storage = nil
            self.relay = nil
            throw error
        }

        // Every fallible step succeeded. The observer tasks started below
        // bind `self.manifest` and `self.storage` once in recordOutbound.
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
    }

    func disable() async {
        isEnabled = false
        // The relay and in-memory peers are cleared; `_fed_peers` keeps the
        // pairings and the next enable() reloads them.
        relay = nil
        // Await each cancelled observer, so no buffered change reaches the
        // outbox after disable returns.
        let tasks = observerTasks
        observerTasks.removeAll()
        for task in tasks { task.cancel() }
        for task in tasks { _ = await task.value }
        for sub in subscribers { sub.finish() }
        subscribers.removeAll()
        // `_fed_outbox` is durable and survives disable.
        peers.removeAll()
        manifest = nil
        storage = nil
        cloudKitOutboxGeneration &+= 1
        cloudKitOutboxAttachment = .unprobed
    }
}
