// TwoEstateFixture+WriteLocal.swift
//
// Local writes on a fixture estate that wait for the write's own outbox entry.
//
// Poll-deadline pattern:
//   writeLocal checks for a new matching outbox entry every 5 ms until it appears.
//   It sleeps between checks rather than yielding, so a waiting test does not keep
//   the cooperative pool busy while the observer it waits for needs a thread. The
//   30-second ContinuousClock deadline only bounds a failure; a coalesced rewrite
//   need not increase the outbox count.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

extension TwoEstateFixture {

    // MARK: - writeLocal

    /// Upsert a row locally and wait until a new matching outbox entry appears,
    /// checking every 5 ms, with a 30-second deadline that only bounds a failure.
    /// Matches the row for UUID keys; otherwise any new entry for the table can
    /// satisfy the wait.
    ///
    /// The observer in CloudKitStateActor fires asynchronously after the upsert and
    /// appends an entry with a fresh UUID. The outbox coalesces on `(table, row_key)`:
    /// a rewrite of a row that is already queued deletes the old entry and inserts a
    /// new one, so the outbox count does not grow. A count test therefore passes on
    /// a leftover entry for another row and never sees a coalesced rewrite. This
    /// waits instead for an entry for this row (this table's entries, when the key is
    /// not a UUID) whose id was not queued before the write, or 30 seconds pass.
    public func writeLocal(
        to engine: CloudKitSyncEngine,
        storage: any Storage,
        table: String = "items",
        primaryKeyColumn: String = "id",
        row: [String: TypedValue]
    ) async throws {
        let rowKey = Self.outboxRowKey(of: row[primaryKeyColumn])
        func ownEntryIDs() async throws -> Set<UUID> {
            // The limit is far above any fixture outbox; the default 256 would
            // hide entries from a large leftover queue.
            Set(try await OutboxStore.readBatch(from: storage, limit: 100_000)
                .filter { $0.tableName == table && (rowKey == nil || $0.rowKey == rowKey) }
                .map(\.id))
        }
        let before = try await ownEntryIDs()

        // Local write (non-sync origin): triggers the storage observer which
        // calls recordOutbound on the engine's actor, appending to the outbox.
        _ = try await storage.rowStore.upsert(
            table: table,
            values: row,
            conflictColumns: [primaryKeyColumn]
        )

        // Poll-deadline: wait for this write's own entry to appear. The deadline
        // only bounds a failure; the wait returns as soon as the entry exists.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while ContinuousClock.now < deadline {
            if !(try await ownEntryIDs()).subtracting(before).isEmpty { return }
            try await Task.sleep(for: .milliseconds(5))
        }
        throw FixtureError.outboxTimeoutAfterWrite(table: table)
    }

    /// The outbox `row_key` text the engine records for a primary-key value:
    /// `UUID.uuidString` (upper case), whether the column holds a `.uuid` or the
    /// text of one. Nil when the value is not a UUID, so the caller matches by table.
    private static func outboxRowKey(of value: TypedValue?) -> String? {
        switch value {
        case .uuid(let id): return id.uuidString
        case .text(let text): return UUID(uuidString: text)?.uuidString
        default: return nil
        }
    }

    /// Upsert estate A's row using primary-key column `id` and wait for its outbox entry.
    public func writeA(table: String = "items", row: [String: TypedValue]) async throws {
        try await writeLocal(to: engineA, storage: storageA, table: table, row: row)
    }

    /// Upsert estate B's row using primary-key column `id` and wait for its outbox entry.
    public func writeB(table: String = "items", row: [String: TypedValue]) async throws {
        try await writeLocal(to: engineB, storage: storageB, table: table, row: row)
    }
}
