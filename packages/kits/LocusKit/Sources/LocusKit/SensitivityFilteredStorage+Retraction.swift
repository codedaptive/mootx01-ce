// SensitivityFilteredStorage+Retraction.swift
//
// Lowering the ceiling: store it, then retract every stored row above it.
//
// ─────────────────────────────────────────────────────────────────────────────
// Dynamic ceiling
//
// The ceiling is dynamic, backed by TierAuthorizationStore. When the user
// revokes authorization for a tier, retractAndLowerCeiling(to:tables:) is called:
//
// 1. Stores the local ceiling first; all gates read that shared ceiling.
// 2. Queries every base row in each requested table, in order.
// 3. Fans out a tombstone for each above-ceiling row, or throws. Earlier deliveries
//    and the lowered ceiling remain in effect if a later row or table fails.
//
// S-290: every live "drawers" output receives these tombstones, whatever table
// they name and whatever events it requested. Before any drawers subscription
// exists, tombstones are held in order and flushed to the first before upstream
// events. After one existed, a retraction with no live recipient throws
// streamTerminated. Upstream completion finishes and deregisters its output;
// consumer termination deregisters it too. Other tables filter their own events
// but never receive ceiling-lowering retractions.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

extension SensitivityFilteredStorage {

    // MARK: Dynamic ceiling

    /// Store `newCeiling` FIRST, then scan every base row in `tables` in order
    /// and retract those above it. Called by SyncController on authorization changes.
    ///
    /// S-290: each synthetic delete (local, nil values, nil HLC and nil changed columns)
    /// goes to every live drawers output regardless of its event set or the
    /// tombstone's table. Before the first drawers subscription, tombstones are
    /// held in order and flushed to that first output before its upstream events.
    /// After one existed, delivery to none throws `streamTerminated`. Buffers are
    /// unbounded; `.streamDropped` retains the Swift yield mapping but cannot
    /// normally occur, so Rust has no twin variant.
    ///
    /// Row identity is a UUID value or a non-empty text id derived by
    /// `RowKeyDerivation`; another id throws `missingRowIdentifier`. A query
    /// error propagates. Failures leave the ceiling set and earlier tombstones
    /// delivered. The inbound deleteSync guard preserves above-ceiling local rows
    /// if a tombstone reflects back. Raising the ceiling changes it immediately;
    /// a scan with nothing above that new threshold emits no tombstones.
    ///
    /// - Parameters:
    ///   - newCeiling: The ceiling to store before the scan.
    ///   - tables: Tables to scan for above-ceiling rows (typically `["drawers"]`).
    public func retractAndLowerCeiling(
        to newCeiling: AdjectiveSensitivity,
        tables: [String]
    ) async throws {
        // Ceiling is updated FIRST so no concurrent observer Task can slip an
        // above-ceiling UPDATE through the stale (higher) ceiling between the
        // last tombstone yield and the lock write.
        _ceiling.withLock { $0 = newCeiling }
        for table in tables {
            let rows = try await base.rowStore.query(
                table: table, where: nil, orderBy: [], limit: nil, offset: nil)
            for row in rows {
                guard exceedsCeiling(row.values, ceiling: newCeiling) else { continue }
                // The row's id as the change's RowKey, derived the way the
                // outbound sync path names the row (`RowKeyDerivation`), so a
                // peer matches the tombstone. `drawers.id` is TEXT: SQLite and
                // PostgreSQL return it as `.text`, in either letter case, and both
                // spellings give one RowKey; an in-memory store may hold the `.uuid`
                // it was given. Only a row with no id, or an empty one, has no
                // RowKey, and the retraction refuses it.
                let rowKey: UUID
                switch row.values["id"] {
                case .uuid(let id)?:
                    rowKey = id
                case .text(let text)? where !text.isEmpty:
                    rowKey = RowKeyDerivation.deterministicRowKey(from: text)
                default:
                    throw SensitivityRetractionError.missingRowIdentifier(table: table)
                }
                try retractions.retract(table: table, rowKey: rowKey)
            }
        }
    }

    /// Internal test seam: each access registers a new unbounded drawers-like
    /// output with no upstream. Its consumer's termination deregisters it; it
    /// otherwise stays open. The first access receives any held tombstones.
    var _retractionStream: AsyncStream<TableChange> {
        let retractions = retractions
        return AsyncStream(bufferingPolicy: .unbounded) { continuation in
            let registration = retractions.register(continuation)
            continuation.onTermination = { [weak retractions] _ in
                retractions?.remove(registration)
            }
        }
    }

    /// The sensitivity ceiling applied to outbound and inbound sync.
    ///
    /// Reads atomically from the internal lock — safe to call from any concurrency domain.
    /// Updated only via `retractAndLowerCeiling(to:tables:)`.
    public var syncCeiling: AdjectiveSensitivity {
        _ceiling.withLock { $0 }
    }
}
