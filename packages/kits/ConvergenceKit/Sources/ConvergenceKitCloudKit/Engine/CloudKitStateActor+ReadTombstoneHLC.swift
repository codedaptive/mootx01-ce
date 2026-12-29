// CloudKitStateActor+ReadTombstoneHLC.swift
//
// `readTombstoneHLC` on a row store: the transaction overload and the row-store
// implementation its `storage:` overload in SyncMetaStore.swift delegates to.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// Transactional variant of `readTombstoneHLC(storage:table:primaryKey:)`.
    ///
    /// `applyLWWInboundDelete` reads the stored tombstone inside its transaction:
    /// it decides from it whether a delete below the stored stamp applies, and
    /// keeps the larger tombstone HLC.
    func readTombstoneHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        try await readTombstoneHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey)
    }

    /// The row's sync HLC only when `is_deleted == 1`; `nil` for no entry or a
    /// live entry. Shared by both `readTombstoneHLC` overloads. A read error is
    /// rethrown as `SyncError.transportFailure` (`InboundApplyRead`).
    func readTombstoneHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        guard let row = try await syncMetaRow(rowStore: rowStore, table: table, primaryKey: primaryKey),
              case .int(let isDeleted) = row["is_deleted"], isDeleted == 1,
              case .blob(let wire) = row["sync_hlc_wire"],
              let hlc = try? HLC(wireBytes: [UInt8](wire)) else { return nil }
        return hlc
    }
}
