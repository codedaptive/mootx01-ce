// TransactionOwnership.swift
//
// Which open storage transactions the current task owns.
//
// A backend that shares one state across tasks (the SQLite connection, the
// InMemory state actor) cannot tell from a write alone whether it belongs to
// an open transaction: the transaction's handle and `storage.rowStore` reach
// the same state, and the backend actor runs other tasks at every await
// inside the transaction's block. The backend therefore marks the block's
// task with the transaction's id. A write whose task carries the id runs
// inside the transaction; any other write waits for it to end.
//
// Task-locals propagate through actor hops, child tasks (`async let`, task
// groups) and unstructured `Task {}`, so everything the block does on its own
// behalf carries the id. They do not propagate into `Task.detached`, a
// DispatchQueue hop or a separately running consumer task, which are foreign:
// a transaction block that waits on such a task while it writes to the same
// storage would wait forever.

import Foundation
import MootProductIdentity
import OSLog

package enum TransactionOwnership {
    /// Ids of the open transactions whose block the current task is running.
    /// A stack rather than one id, so a task inside transactions on two
    /// different storages owns both.
    @TaskLocal package static var owned: [UUID] = []

    /// How long a held write or transaction waits between stall reports. The
    /// wait itself has no timeout (nothing is ever let in early); the report
    /// turns a hang (a block awaiting a foreign writer, two storages writing
    /// into each other's open transactions) into a named fault in the log.
    package static let stallReportInterval: Duration = .seconds(30)

    /// Log for stall reports from every backend's gate.
    package static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem,
                                    category: "PersistenceKit.TransactionGate")

    /// Report that `waiting` callers have waited `seconds` for transaction `owner`.
    package static func reportStall(backend: String, owner: UUID, waiting: Int, seconds: Int) {
        log.fault("""
            \(backend, privacy: .public): \(waiting, privacy: .public) caller(s) held \(seconds, privacy: .public) s \
            behind open transaction \(owner.uuidString, privacy: .public); they run when it ends
            """)
    }
}
