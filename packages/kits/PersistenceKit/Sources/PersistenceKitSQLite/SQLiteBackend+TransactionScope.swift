// SQLiteBackend+TransactionScope.swift
//
// The task-local scope marking the transaction block running on a backend.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// The transaction block currently executing on a backend, carried in a
    /// task-local so a block that re-enters `runTransaction` on its OWN
    /// backend (which could never be granted: the block is the holder) is
    /// recognised and refused at once instead of waiting forever. Child tasks
    /// of the block inherit it; the scope is marked closed when the block
    /// ends, so a task that outlives its transaction is not mistaken for a
    /// nested caller. Detached tasks do not inherit task-locals and are
    /// treated as ordinary waiters.
    final class TransactionScope: @unchecked Sendable {
        let backend: ObjectIdentifier
        private let lock = NSLock()
        private var open = true
        init(backend: ObjectIdentifier) { self.backend = backend }
        var isOpen: Bool { lock.withLock { open } }
        func close() { lock.withLock { open = false } }
    }
}
