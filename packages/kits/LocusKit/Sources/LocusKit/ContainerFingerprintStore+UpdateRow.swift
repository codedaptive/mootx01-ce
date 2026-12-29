import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension ContainerFingerprintStore {
    /// Read one container row, change it, and write it back as ONE
    /// transaction (LOCUSKIT_SPEC B-7b), so a concurrent writer's OR or AND
    /// is never read before it lands and then overwritten. `change` maps the
    /// current row (nil when the container has none) to the row to write, or
    /// nil to write nothing.
    ///
    /// The transaction first updates the row's own `updatedAt`. On
    /// PostgreSQL that takes the row lock, so a second writer waits there
    /// until the first commits and, at READ COMMITTED, then reads the
    /// committed row; SQLite's transaction is `BEGIN IMMEDIATE` and already
    /// holds the write lock. When no row exists the new one is INSERTed, not
    /// upserted: two first writers on PostgreSQL both find no row, and the
    /// second's insert waits for the first's and fails with `duplicateKey`
    /// instead of overwriting it. That transaction rolls back and the update
    /// runs again, finding the row. Only that race retries, at most
    /// `attempts` times; these updates never delete the row, so one retry
    /// finds it.
    ///
    /// Every read and write goes through the transaction's own row store:
    /// the storage's pooled one is another connection on PostgreSQL, outside
    /// the transaction (PERSISTENCEKIT_SPEC B-2a).
    ///
    /// Preconditions (B-7b): never called inside an open storage transaction
    /// (every caller runs after its own commit; SQLite would wait 60 s for
    /// the outer transaction and refuse, PostgreSQL would wait on a row the
    /// outer transaction holds), and one fingerprint row per transaction (the
    /// room row and the wing roll-up are two calls), so two writers never
    /// each hold a row the other waits for.
    func updateRow(wing: String, room: String, now: Date,
                           _ change: @escaping @Sendable (ContainerFingerprint?) -> ContainerFingerprint?)
        async throws {
        let attempts = 3
        let predicate = Self.rowPredicate(wing: wing, room: room)
        for attempt in 1...attempts {
            do {
                try await storage.transaction(isolation: .readCommitted) { txn in
                    let rows = txn.rowStore
                    let locked = try await rows.update(
                        table: Self.table, values: ["updatedAt": .timestamp(now)], where: predicate)
                    var current: ContainerFingerprint?
                    if locked > 0 {
                        current = try await rows.query(table: Self.table, where: predicate,
                                                       orderBy: [], limit: 1, offset: nil)
                            .first.map(Self.fingerprintFromRow)
                    }
                    guard let next = change(current) else { return }
                    let values = Self.rowValues(wing: wing, room: room, next, now: now)
                    if locked == 0 {
                        _ = try await rows.insert(table: Self.table, values: values)
                    } else {
                        _ = try await rows.update(table: Self.table, values: values, where: predicate)
                    }
                }
                return
            } catch StorageError.duplicateKey where attempt < attempts {
                continue
            }
        }
    }
}
