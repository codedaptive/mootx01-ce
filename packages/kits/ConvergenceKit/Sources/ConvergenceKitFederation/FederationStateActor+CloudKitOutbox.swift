// FederationStateActor+CloudKitOutbox.swift
//
// FederationStateActor's purge of CloudKit's parked outbox entries and the
// cached attach of CKSideSchema it waits on.

import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    // MARK: - CloudKit parked-outbox purge

    /// Removes CloudKit's parked `_ck_outbox` entries for a row a tombstone
    /// just deleted, so a parked edit cannot resurrect the row in the cloud
    /// (CONVERGENCEKIT_SPEC B-9, B-12). `_ck_outbox` belongs to `CKSideSchema`,
    /// not to Federation's side declaration, so the purge runs only once that
    /// declaration is attached on this storage:
    ///
    /// - The CloudKit ledger version (`currentSchemaVersion(for:)`, forwarded
    ///   by every production storage wrapper) is read while unattached. 0 means
    ///   no CloudKit side schema on this storage: skip, touching no `_ck_*`
    ///   table, and probe again on the next tombstone.
    /// - Equal to `CKSideSchema`'s version: attach with `openExisting(schema:)`
    ///   (no DDL, no ledger write), once per enable, then purge. Tombstones
    ///   that reach the purge while that attach runs await it rather than
    ///   attaching again.
    ///
    /// That state is cached per enable (`cloudKitOutboxAttachment`) and used
    /// only while `generation`, captured with `storage`, is still current. A
    /// tombstone from a pull that outlived its enable runs the same decision
    /// against its own storage without reading or writing the cache.
    ///
    /// A failed per-entry delete is skipped. The tombstone's own transaction
    /// has already committed by then.
    ///
    /// With `bound` nil every parked entry for the row is removed. With a
    /// bound (an LWW delete applied below the stored tombstone stamp) only
    /// those strictly older than it are, so a parked local write newer than
    /// the delete is kept (`OutboxStore.deleteMatchingParked(tableName:rowKey:olderThan:from:)`).
    func purgeParkedCloudKitOutbox(for record: SyncRecord, storage: any Storage,
                                           generation: UInt64, olderThan bound: HLC? = nil) async throws {
        guard try await attachCloudKitSideSchema(storage: storage, generation: generation) else { return }
        let rowKey = record.rowKey.uuidString
        _ = try await InboundApplyRead.run(table: CKSideSchema.outboxTable) {
            guard let bound else {
                return try await OutboxStore.deleteMatchingParked(
                    tableName: record.table, rowKey: rowKey, from: storage)
            }
            return try await OutboxStore.deleteMatchingParked(
                tableName: record.table, rowKey: rowKey, olderThan: bound, from: storage)
        }
    }

    /// Whether `CKSideSchema` is attached on `storage`, attaching it if the
    /// ledger is current. While `generation` is current, `storage` is the
    /// enable's and the decision goes through the cached state. Every await
    /// can let another tombstone, a `disable` or an `enable` run on this
    /// actor, so the generation and the state are checked again after each
    /// one. Once the enable has ended, the uncached decision answers for
    /// `storage`.
    private func attachCloudKitSideSchema(storage: any Storage, generation: UInt64) async throws -> Bool {
        while generation == cloudKitOutboxGeneration {
            switch cloudKitOutboxAttachment {
            case .cannotAttach:
                return false
            case .attached:
                return true
            case .attaching(let task):
                // The task attaches this enable's storage, which is `storage`.
                let outcome: CloudKitOutboxAttachOutcome
                do {
                    outcome = try await task.value
                } catch {
                    settleCloudKitOutboxAttach(task, as: .unprobed)
                    throw error
                }
                settleCloudKitOutboxAttach(task, as: outcome == .attached ? .attached : .cannotAttach)
                return outcome == .attached
            case .unprobed:
                let ledgerVersion = try await Self.readCloudKitLedgerVersion(storage: storage)
                // Another tombstone may have settled or started the attach
                // meanwhile, or the enable may have ended: decide again.
                guard generation == cloudKitOutboxGeneration, case .unprobed = cloudKitOutboxAttachment else {
                    continue
                }
                if ledgerVersion == 0 { return false }
                guard ledgerVersion == CKSideSchema.declaration.version else {
                    cloudKitOutboxAttachment = .cannotAttach
                    logCloudKitOutboxCannotAttach()
                    return false
                }
                let storageToAttach = storage
                cloudKitOutboxAttachment = .attaching(Task {
                    try await Self.openCloudKitSideSchema(storage: storageToAttach)
                })
            }
        }
        return try await Self.attachCloudKitSideSchemaUncached(storage: storage)
    }

    /// Stores the result of the attach `task` while it is still this
    /// enable's attach; a later enable has its own state. `.cannotAttach` is
    /// logged here, so once per enable.
    private func settleCloudKitOutboxAttach(_ task: Task<CloudKitOutboxAttachOutcome, any Error>,
                                            as settled: CloudKitOutboxAttachment) {
        guard case .attaching(let running) = cloudKitOutboxAttachment, running == task else { return }
        cloudKitOutboxAttachment = settled
        if case .cannotAttach = settled { logCloudKitOutboxCannotAttach() }
    }

    private func logCloudKitOutboxCannotAttach() {
        logger.notice("federation: the CloudKit side tables on this storage cannot be attached; parked CloudKit outbox entries are not purged until the next enable")
    }
}
