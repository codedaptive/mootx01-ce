// SQLiteBackend+StallReports.swift
//
// The backend's stall reports while a transaction holds writes.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func reportStallsWhileHeld(owner: UUID) {
        guard stallReport == nil else { return }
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
        // Another transaction now owns the gate: its reporter (if any) is not
        // this one, so leave the handle alone.
        guard transactionOwner == owner else { return false }
        // Nothing left to report: end this reporter, so a later group of held
        // writes in the same transaction starts a fresh one.
        guard !waitingWrites.isEmpty else { stallReport = nil; return false }
        TransactionOwnership.reportStall(backend: "SQLite", owner: owner, waiting: waitingWrites.count, seconds: seconds)
        return true
    }

    /// Close the gate after a COMMIT or ROLLBACK and run the writes that
    /// waited, in arrival order, each as its own autocommit statement. Their
    /// errors go to their own callers.
    func releaseTransactionOwner() {
        transactionOwner = nil
        stallReport?.cancel()
        stallReport = nil
        let waiting = waitingWrites
        waitingWrites.removeAll()
        for write in waiting { write(self) }
    }
}
