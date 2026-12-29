// ShadowSwapTests+FaultRowStore.swift: the fault-injecting row store of the flip tests.

import Foundation
import PersistenceKit

// MARK: - Fault injection types (interrupted flip)

/// Error thrown by the fault-injecting RowStore to abort mid-flip.
private struct MidFlipAbortError: Error {}

/// Fault-injecting RowStore decorator for the interrupted-flip test.
///
/// Wraps a real RowStore and intercepts `upsert` calls to `vector_generations`.
/// When armed (`arm()` called), the SECOND upsert to that table throws
/// `MidFlipAbortError`, simulating a process crash inside
/// `publishShadowGeneration`'s atomic transaction before all models are written.
///
/// With the real single-transaction flip: the error propagates to the catch
/// block → the transaction rolls back → the database reverts to its pre-publish
/// state → both models remain on the old serving generation.
///
/// With a de-transactionalized flip: the first model's upsert is already
/// committed when the second throws; the mixed state survives the rollback
/// and one model serves the new generation while the other still serves the old.
/// This is exactly what the gate discriminates.
///
/// All non-intercepted methods forward directly to the wrapped RowStore.
/// `@unchecked Sendable`: each test builds its own instance and drives it
/// serially through the VectorStore actor (the test task awaits each call in
/// turn), so the mutable counter is never accessed concurrently.
final class FaultRowStore: RowStore, @unchecked Sendable {

    /// The armed state and upsert count, shared by the storage-level row
    /// store and the one over each transaction block's row store, so the
    /// count spans both.
    private final class State: @unchecked Sendable {
        /// Armed state: when true, upserts to vector_generations are counted.
        var armed = false
        /// Count of upserts to `vector_generations` since arming.
        var upsertToGenCount = 0
        /// Runs just before the armed fault throws, while the flip's
        /// transaction is still open.
        var onFault: (@Sendable () async throws -> Void)?
        /// Runs once, after the next whole-registry read (a `.isTrue` query
        /// on `vector_generations`) returns from the backing store and before
        /// its rows reach the caller.
        var afterRegistryScan: (@Sendable () async throws -> Void)?
    }

    private let backing: any RowStore
    private let state: State

    init(backing: any RowStore) {
        self.backing = backing
        self.state = State()
    }

    private init(backing: any RowStore, state: State) {
        self.backing = backing
        self.state = state
    }

    /// The same fault over a transaction block's row store: VectorStore's
    /// flip writes through the block's handle (PERSISTENCEKIT_SPEC B-2a).
    func over(_ backing: any RowStore) -> FaultRowStore {
        FaultRowStore(backing: backing, state: state)
    }

    /// Arm the fault. The NEXT upsert to `vector_generations` succeeds;
    /// the SECOND throws `MidFlipAbortError`. Idempotent.
    func arm() {
        state.armed = true
        state.upsertToGenCount = 0
    }

    /// Run `hook` just before the armed fault throws.
    func onFault(_ hook: @escaping @Sendable () async throws -> Void) {
        state.onFault = hook
    }

    /// Run `hook` once, after the next whole-registry read returns.
    func afterRegistryScan(_ hook: @escaping @Sendable () async throws -> Void) {
        state.afterRegistryScan = hook
    }

    // MARK: - Fault-intercepted upsert

    @discardableResult
    func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        if state.armed && table == "vector_generations" {
            state.upsertToGenCount += 1
            // First upsert (model-A) passes through; second (model-B) faults.
            if state.upsertToGenCount == 2 {
                try await state.onFault?()
                throw MidFlipAbortError()
            }
        }
        return try await backing.upsert(
            table: table, values: values, conflictColumns: conflictColumns)
    }

    // MARK: - Pass-through delegation

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await backing.insert(table: table, values: values)
    }

    @discardableResult
    func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        try await backing.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await backing.delete(table: table, where: predicate)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        let rows = try await backing.query(
            table: table, where: predicate,
            orderBy: orderBy, limit: limit, offset: offset)
        if table == "vector_generations", case .isTrue? = predicate, let hook = state.afterRegistryScan {
            state.afterRegistryScan = nil
            try await hook()
        }
        return rows
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await backing.count(table: table, where: predicate)
    }
}
