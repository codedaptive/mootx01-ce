import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    /// A Federation engine that counts the public disables it receives and can arm a
    /// fault on `faults` once its own enable has returned. Every other call is the real
    /// `FederationSyncEngine`; nothing is faked.
    final class ProbeEngine: SyncEngine, @unchecked Sendable {
        // @unchecked: the disable count and the one-shot arm are guarded by `lock`.
        private let inner = FederationSyncEngine()
        private let faults: FaultingStorage
        private let lock = NSLock()
        private var armAfterEnable: String?
        private var disables = 0

        init(faults: FaultingStorage, armAfterEnable table: String? = nil) {
            self.faults = faults
            self.armAfterEnable = table
        }

        /// The public disables received so far.
        var disableCount: Int {
            lock.lock()
            defer { lock.unlock() }
            return disables
        }

        func enable(manifest: SyncManifest, storage: any Storage) async throws {
            try await inner.enable(manifest: manifest, storage: storage)
            if let table = takeArm() {
                faults.arm(table: table)
            }
        }

        func disable() async throws {
            countDisable()
            try await inner.disable()
        }

        /// Synchronous, so the lock is never held across a suspension point.
        private func countDisable() {
            lock.lock()
            disables += 1
            lock.unlock()
        }

        func push() async throws -> SyncReceipt { try await inner.push() }

        func pull() async throws -> SyncReceipt { try await inner.pull() }

        func subscribe() -> AsyncStream<SyncEvent> { inner.subscribe() }

        var state: SyncState {
            get async { await inner.state }
        }

        /// The one-shot arm: returned once, then cleared.
        private func takeArm() -> String? {
            lock.lock()
            defer { lock.unlock() }
            let table = armAfterEnable
            armAfterEnable = nil
            return table
        }
    }

    /// A SyncEngine whose pull returns a fixed receipt and counts its calls. It is a protocol
    /// fixture for the composition pull's receipt and ordering. It carries no transport.
    final class ReceiptEngine: SyncEngine, @unchecked Sendable {
        // @unchecked: `pulls` is guarded by `lock`.
        private let receipt: SyncReceipt
        private let lock = NSLock()
        private var pulls = 0

        init(receipt: SyncReceipt) {
            self.receipt = receipt
        }

        /// The pulls received so far.
        var pullCount: Int {
            lock.lock()
            defer { lock.unlock() }
            return pulls
        }

        func enable(manifest: SyncManifest, storage: any Storage) async throws {}

        func disable() async throws {}

        func push() async throws -> SyncReceipt { receipt }

        func pull() async throws -> SyncReceipt {
            countPull()
            return receipt
        }

        /// Synchronous, so the lock is never held across a suspension point.
        private func countPull() {
            lock.lock()
            pulls += 1
            lock.unlock()
        }

        func subscribe() -> AsyncStream<SyncEvent> {
            AsyncStream<SyncEvent> { $0.finish() }
        }

        var state: SyncState {
            get async { await FederationSyncEngine().state }
        }
    }

    /// A test-only SyncEngine for the CloudKit schema gate. `enable` calls the public
    /// `CKSideSchema.ensure(storage:)` as the normal initialization; nothing else touches the estate.
    /// It is not a CloudKit engine and carries no transport.
    final class CloudKitSchemaAdapter: SyncEngine, Sendable {
        func enable(manifest: SyncManifest, storage: any Storage) async throws {
            try await CKSideSchema.ensure(storage: storage)
        }

        func disable() async throws {}

        func push() async throws -> SyncReceipt {
            SyncReceipt(pushed: 0, pulled: 0, conflicts: 0, timestamp: tExpunge)
        }

        func pull() async throws -> SyncReceipt {
            SyncReceipt(pushed: 0, pulled: 0, conflicts: 0, timestamp: tExpunge)
        }

        func subscribe() -> AsyncStream<SyncEvent> {
            AsyncStream<SyncEvent> { $0.finish() }
        }

        var state: SyncState {
            get async { await FederationSyncEngine().state }
        }
    }
}
