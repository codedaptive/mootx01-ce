// SQLiteBackend+Gate.swift
//
// The backend's transaction gate and its test seams.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Install (or clear) the per-transaction timing observer. Test seam.
    func setTransactionObserver(_ observer: (@Sendable (_ waited: Duration, _ held: Duration) -> Void)?) {
        transactionObserver = observer
    }

    /// Test seam: transaction openers in `gateWaiters`, not plain writes.
    /// Reads the queue and never changes it.
    func gateWaiterCount() -> Int {
        gateWaiters.count
    }

    /// Test seam: plain writes and bulk-write closes in `waitingWrites` parked
    /// behind a transaction, not transaction openers. Reads the queue and never changes it.
    func waitingWriteCount() -> Int {
        waitingWrites.count
    }

    /// Throw `transactionConflict` when the calling task is inside a
    /// transaction block of THIS backend: waiting for the gate would wait on
    /// the caller itself.
    func refuseNestedTransaction(operation: String) throws {
        if let scope = Self.currentScope, scope.isOpen, scope.backend == ObjectIdentifier(self) {
            throw StorageError.transactionConflict(
                detail: "nested transactions not supported — \(operation) requested from inside an open transaction block on the same backend")
        }
    }

    /// Take the connection for one transaction, parking behind the current
    /// holder and any earlier waiters. On return the caller owns the gate
    /// (`gate == .held`) and must call `releaseGate()` exactly once.
    /// A cancelled waiter leaves the queue and throws `CancellationError`.
    func acquireGate() async throws {
        if gate == .free {
            gate = .held
            return
        }
        let id = nextGateWaiterID
        nextGateWaiterID += 1
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
                gateWaiters.append((id, continuation))
            }
        } onCancel: {
            Task { await self.cancelGateWaiter(id) }
        }
    }

    private func cancelGateWaiter(_ id: UInt64) {
        guard let index = gateWaiters.firstIndex(where: { $0.id == id }) else { return }
        gateWaiters.remove(at: index).continuation.resume(throwing: CancellationError())
    }

    /// End the current transaction: hand the gate to the oldest waiter, or
    /// mark the gate free when nobody waits. `gate` stays `.held` across a
    /// handoff so no newcomer can overtake the queue.
    func releaseGate() {
        if gateWaiters.isEmpty {
            gate = .free
        } else {
            gateWaiters.removeFirst().continuation.resume()
        }
    }
}
