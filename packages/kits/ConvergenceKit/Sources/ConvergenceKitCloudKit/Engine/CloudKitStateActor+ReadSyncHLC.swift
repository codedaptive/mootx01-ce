// CloudKitStateActor+ReadSyncHLC.swift
//
// `readSyncHLC` on a row store: the transaction overload and the row-store
// implementation its `storage:` overload in SyncMetaStore.swift delegates to.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// Transactional variant of `readSyncHLC(storage:table:primaryKey:pkColumn:)`.
    ///
    /// `applyLWWInboundDelete` decides apply or drop from a read inside its own
    /// transaction, so the decision and its writes see the same stamp.
    func readSyncHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID, pkColumn: String
    ) async throws -> HLC? {
        try await readSyncHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey)
    }

    /// The row's sync HLC, whatever `is_deleted` says; `nil` when there is no
    /// entry. Shared by both `readSyncHLC` overloads. A read error is rethrown as
    /// `SyncError.transportFailure` (`InboundApplyRead`).
    func readSyncHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        guard let row = try await syncMetaRow(rowStore: rowStore, table: table, primaryKey: primaryKey),
              case .blob(let wire) = row["sync_hlc_wire"],
              let hlc = try? HLC(wireBytes: [UInt8](wire)) else { return nil }
        return hlc
    }
}
