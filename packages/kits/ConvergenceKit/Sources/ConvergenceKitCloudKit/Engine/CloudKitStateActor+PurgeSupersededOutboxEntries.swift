// CloudKitStateActor+PurgeSupersededOutboxEntries.swift
//
// `purgeSupersededOutboxEntries`: the outbox purge every winning inbound apply
// runs inside its transaction (ApplyInbound.swift, applyLWWInboundDelete).

import Foundation
import ConvergenceKit
import PersistenceKit

extension CloudKitStateActor {

    /// An older queued write must not outlive the winning apply: push has no HLC
    /// gate and could otherwise restore its stale value or resurrect a deleted row.
    /// Wrap only this purge's errors so pull and replay can distinguish them from
    /// applying-write refusals without changing other apply failures.
    func purgeSupersededOutboxEntries(
        _ decoded: DecodedRecord,
        in transaction: any StorageTransaction
    ) async throws {
        do {
            try await OutboxStore.deleteMatchingOlderThan(
                tableName: decoded.table, rowKey: decoded.rowKey.uuidString,
                hlc: decoded.syncMeta.hlc, in: transaction.rowStore)
        } catch {
            throw CloudKitInboundPurgeFailure(underlyingError: error)
        }
    }
}
