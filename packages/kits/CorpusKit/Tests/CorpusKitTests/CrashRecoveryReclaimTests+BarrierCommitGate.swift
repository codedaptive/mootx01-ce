// Past 150 lines: the drain barrier commit fixture for CrashRecoveryReclaimTests's tests; one file keeps the fixture whole.

import CorpusKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Synchronization
import Testing

@testable import CorpusKit

extension CrashRecoveryReclaimTests {
    // ─── Drain barrier commit fixture ───────────────────────────────────────────

    /// The events the barrier-commit tests wait on, emitted by the storage wrapper.
    enum BarrierCommitEvent: Sendable, Equatable {
        /// The terminal cur -> done update ran, and its transaction is held before COMMIT.
        case terminalHeld
        /// The n-th terminal cur -> done update ran, before its transaction's COMMIT.
        case terminalWritten(Int)
    }

    /// Holds selected terminal completion transactions open before COMMIT. Terminal writes are
    /// numbered from 1 in the order they run. By default only the first is held.
    final class BarrierCommitGate: Sendable {
        private struct State {
            var written = 0
            var released = false
            var releasedTerminals: Set<Int> = []
            var parked: [Int: CheckedContinuation<Void, Never>] = [:]
        }
        private let holds: Set<Int>
        private let state = Mutex(State())
        let events: AsyncStream<BarrierCommitEvent>
        private let continuation: AsyncStream<BarrierCommitEvent>.Continuation

        init(holdingTerminals holds: Set<Int> = [1]) {
            self.holds = holds
            let made = AsyncStream.makeStream(of: BarrierCommitEvent.self, bufferingPolicy: .unbounded)
            events = made.stream
            continuation = made.continuation
        }

        /// Numbers one terminal write, reports it, and returns its number.
        func noteTerminalWrite() -> Int {
            let index = state.withLock { s -> Int in
                s.written += 1
                return s.written
            }
            continuation.yield(.terminalWritten(index))
            return index
        }

        /// Parks terminal write `index` before COMMIT when it is held and not yet released.
        /// Any other write, or a held write reached after its release, passes straight through.
        func holdTerminalCommit(_ index: Int) async {
            await withCheckedContinuation { (waiter: CheckedContinuation<Void, Never>) in
                let park = state.withLock { s -> Bool in
                    guard holds.contains(index), !s.released, !s.releasedTerminals.contains(index) else {
                        return false
                    }
                    s.parked[index] = waiter
                    return true
                }
                guard park else {
                    waiter.resume()
                    return
                }
                continuation.yield(.terminalHeld)
            }
        }

        /// Ends every hold so parked transactions can resume toward COMMIT, and later holds pass through.
        func release() {
            let pending = state.withLock { s -> [CheckedContinuation<Void, Never>] in
                s.released = true
                let all = Array(s.parked.values)
                s.parked = [:]
                return all
            }
            for waiter in pending { waiter.resume() }
        }

        /// Ends the hold on one terminal write so its parked transaction can resume toward COMMIT.
        func release(terminal index: Int) {
            let pending = state.withLock { s -> CheckedContinuation<Void, Never>? in
                s.releasedTerminals.insert(index)
                return s.parked.removeValue(forKey: index)
            }
            pending?.resume()
        }

        /// Waits for terminal write `index`. The bound throws on stalled fixture setup;
        /// it does not measure whether the barrier returned before a commit.
        func awaitTerminalWritten(_ index: Int) async throws {
            guard await awaitEvent(.terminalWritten(index), within: .seconds(30)) else {
                throw BarrierCommitWaitTimedOut(label: "terminal write \(index)")
            }
        }

        /// True when `wanted` arrives first; false if the timer or stream ends first.
        /// The timeout bounds fixture setup, not the barrier's negative assertion.
        /// Both children end on cancellation, so the group never waits on a parked task.
        func awaitEvent(_ wanted: BarrierCommitEvent, within timeout: Duration) async -> Bool {
            let events = self.events
            return await withTaskGroup(of: Bool.self, returning: Bool.self) { group in
                group.addTask {
                    for await event in events where event == wanted { return true }
                    return false
                }
                group.addTask {
                    _ = try? await Task.sleep(for: timeout)
                    return false
                }
                let first = await group.next() ?? false
                group.cancelAll()
                return first
            }
        }
    }

    /// Records whether the transaction being run wrote a terminal (`done`) queue row.
    final class BarrierCommitMarks: Sendable {
        let terminalWritten = Mutex<Bool>(false)
    }

    /// Forwards every call to the real row store, and records a terminal write on the transaction's marks.
    struct BarrierCommitRows: RowStore {
        let inner: any RowStore
        let marks: BarrierCommitMarks?

        /// Forward insertion to the backend's row store.
        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await inner.insert(table: table, values: values)
        }
        /// Forward upsert to the backend's row store.
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        /// Record a terminal completion write, then forward the update.
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            if let marks, table == queueKitTableName, case .text("done")? = values["status"] {
                marks.terminalWritten.withLock { $0 = true }
            }
            return try await inner.update(table: table, values: values, where: predicate)
        }
        /// Forward deletion to the backend's row store.
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await inner.delete(table: table, where: predicate)
        }
        /// Forward queries to the backend's row store.
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        /// Forward counts to the backend's row store.
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await inner.count(table: table, where: predicate)
        }
    }

    /// Supplies the marking row store inside the backend's own transaction.
    struct BarrierCommitTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let marks: BarrierCommitMarks
        var rowStore: any RowStore { BarrierCommitRows(inner: inner.rowStore, marks: marks) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    /// A real SQLite queue storage whose terminal completion transaction is held before COMMIT.
    /// Everything else forwards unchanged.
    final class BarrierCommitStorage: Storage {
        let inner: any Storage
        let gate: BarrierCommitGate
        /// Runs inside a terminal write's transaction, after its update and before COMMIT.
        let replenish: (@Sendable (any StorageTransaction) async throws -> Void)?

        init(inner: any Storage, gate: BarrierCommitGate,
             replenish: (@Sendable (any StorageTransaction) async throws -> Void)? = nil) {
            self.inner = inner
            self.gate = gate
            self.replenish = replenish
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { BarrierCommitRows(inner: inner.rowStore, marks: nil) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

        /// Forward schema opening to the backend.
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        /// Forward existing-schema opening to the backend.
        func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
        /// Close the backend.
        func close() async { await inner.close() }
        /// Run the block inside the backend's transaction. Successful terminal-writing blocks
        /// are numbered, and those selected by the gate park before COMMIT until released.
        func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            let gate = self.gate
            let replenish = self.replenish
            return try await inner.transaction(isolation: isolation) { transaction in
                let marks = BarrierCommitMarks()
                let result = try await block(BarrierCommitTransaction(inner: transaction, marks: marks))
                if marks.terminalWritten.withLock({ $0 }) {
                    try await replenish?(transaction)
                    let index = gate.noteTerminalWrite()
                    await gate.holdTerminalCommit(index)
                }
                return result
            }
        }
        /// Forward inventory capture to the backend.
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        /// Read the backend's schema version.
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        /// Read the schema version for one kit.
        func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
        /// Forward schema ownership renaming to the backend.
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        /// Forward migration to the backend.
        func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    }
}
