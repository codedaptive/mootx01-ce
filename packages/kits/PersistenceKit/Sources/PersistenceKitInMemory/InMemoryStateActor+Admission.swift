// InMemoryStateActor+Admission.swift
//
// The transaction owner and foreign-write gate: admission of plain writes and
// transaction openers in arrival order, and the stall reporter.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    /// Test seam: plain writes and transaction openers share `waiters`, so both
    /// are counted. Reads the queue and never changes it.
    func waiterCount() -> Int {
        waiters.count
    }

    private var currentTaskOwnsTransaction: Bool {
        guard let owner = transactionOwner else { return false }
        return TransactionOwnership.owned.contains(owner)
    }

    /// Make transaction `id` the owner, waiting for any open transaction,
    /// earlier arrivals and in-flight writes. Returns false (and opens
    /// nothing) for a nested transaction of the current owner.
    func openTransaction(_ id: UUID) async -> Bool {
        if currentTaskOwnsTransaction { return false }
        if transactionOwner == nil && waiters.isEmpty && !admittedWritePending && writesInFlight == 0 {
            transactionOwner = id
            return true
        }
        await withCheckedContinuation {
            waiters.append(.open(id, $0))
            reportStallsWhileHeld()
        }
        return true
    }

    /// Close the outermost level of the open transaction and admit waiters.
    func closeTransaction() {
        transactionOwner = nil
        // Levels still open when the outermost closes escaped it: orphan them.
        orphanedLevels.formUnion(openLevels.dropFirst())
        openLevels.removeAll()
        stallReport?.cancel()
        stallReport = nil
        admitNext()
    }

    private func reportStallsWhileHeld() {
        guard stallReport == nil, let owner = transactionOwner else { return }
        stallReport = Task { [weak self] in
            var seconds = 0
            while !Task.isCancelled {
                try? await Task.sleep(for: TransactionOwnership.stallReportInterval)
                seconds += Int(TransactionOwnership.stallReportInterval.components.seconds)
                guard !Task.isCancelled, let self, await self.reportStall(owner: owner, seconds: seconds) else { return }
            }
        }
    }

    private func reportStall(owner: UUID, seconds: Int) -> Bool {
        // Another transaction now owns the state: its reporter (if any) is
        // not this one, so leave the handle alone.
        guard transactionOwner == owner else { return false }
        // Nothing left to report: end this reporter, so a later group of held
        // callers in the same transaction starts a fresh one.
        guard !waiters.isEmpty else { stallReport = nil; return false }
        TransactionOwnership.reportStall(backend: "InMemory", owner: owner, waiting: waiters.count, seconds: seconds)
        return true
    }

    /// Admission for one write. Returns true when the write was counted in
    /// flight, in which case the writer calls `writeFinished()` when done.
    /// Row, audit and blob writes use it, and so does schema and dataset DDL:
    /// a rollback restores the whole state, so a foreign DDL write admitted
    /// into an open transaction would be erased with it.
    func admitWrite() async -> Bool {
        if currentTaskOwnsTransaction { return false }
        if transactionOwner == nil && waiters.isEmpty && !admittedWritePending {
            writesInFlight += 1
            return true
        }
        await withCheckedContinuation {
            waiters.append(.write($0))
            reportStallsWhileHeld()
        }
        // Admitted by `admitNext`, which counted this write in flight. The
        // next waiter may be admitted now: it resumes only after this actor
        // segment, which carries on into this write's mutation.
        admittedWritePending = false
        admitNext()
        return true
    }

    func writeFinished() {
        writesInFlight -= 1
        admitNext()
    }

    /// Admit the head waiter if the state is free for it: a write needs no
    /// open transaction; a transaction also needs no write in flight.
    private func admitNext() {
        guard transactionOwner == nil, !admittedWritePending, let head = waiters.first else { return }
        switch head {
        case .write(let continuation):
            waiters.removeFirst()
            admittedWritePending = true
            writesInFlight += 1
            continuation.resume()
        case .open(let id, let continuation):
            guard writesInFlight == 0 else { return }
            waiters.removeFirst()
            transactionOwner = id
            continuation.resume()
        }
    }
}
