// PersistenceKitBackend+NewestSubmittedAt.swift
//
// PersistenceKitBackend's newestSubmittedAt: the newest submit stamp of one
// stream's "new" and "cur" rows, in one query.

import Foundation
import SubstrateTypes
import PersistenceKit

extension PersistenceKitBackend {
    /// The greatest `submittedAt` among `stream`'s "new" and "cur" rows; nil
    /// when there are none. One query, so one snapshot: a concurrent reclaim
    /// ("cur" → "new") cannot hide a job between two reads. Every row is
    /// decoded and the answer is the max by `HLC`'s own ordering, so it never
    /// depends on how a storage backend orders the stamp columns. An
    /// undecodable row is skipped as inspection reads skip it
    /// (QUEUEKIT_SPEC §6, Decode). Reads only; no row changes.
    public func newestSubmittedAt(stream: StreamID) async throws -> HLC? {
        func col(_ name: String) -> Column { Column(table: queueKitTableName, name: name) }
        let rows = try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.query(
                table: queueKitTableName,
                where: .and([
                    .in(col("status"), [.text("new"), .text("cur")]),
                    .eq(col("stream_id"), .text(stream.rawValue)),
                ]))
        }
        return rows.compactMap { try? Self.decodeRow($0).submittedAt }.max()
    }
}
