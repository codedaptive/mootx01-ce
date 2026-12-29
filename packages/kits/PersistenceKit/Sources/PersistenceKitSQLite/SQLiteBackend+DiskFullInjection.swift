// SQLiteBackend+DiskFullInjection.swift
//
// The backend's disk-full fault seam (DEBUG builds only).

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// The fault seam's write trigger: count this write and, when it is the
    /// chosen one, behave as SQLite does when a statement hits a full disk:
    /// roll the open transaction back and fail with SQLITE_FULL. A no-op in
    /// release builds.
    func failIfDiskFullInjected() throws {
        #if DEBUG
        guard let remaining = diskFullAtWrite else { return }
        guard remaining <= 1 else { diskFullAtWrite = remaining - 1; return }
        diskFullAtWrite = nil
        try simulateDiskFull()
        #endif
    }

    /// The fault seam's pre-read trigger (see `diskFullAtPreRead`). A no-op in
    /// release builds.
    func failIfDiskFullInjectedAtPreRead() throws {
        #if DEBUG
        guard diskFullAtPreRead else { return }
        diskFullAtPreRead = false
        try simulateDiskFull()
        #endif
    }

    #if DEBUG
    /// What SQLite does when a statement hits a full disk: the open
    /// transaction is rolled back and the statement fails with SQLITE_FULL.
    private func simulateDiskFull() throws {
        if !connection.isAutocommit { try? connection.exec("ROLLBACK") }
        throw StorageError.backendError(underlying: "step: database or disk is full (SQLITE_FULL, injected)")
    }

    /// Test-only (PERSISTENCEKIT_SPEC B-2c): make the `write`-th gated write
    /// from now (1 = the next) fail as a full disk does. See `diskFullAtWrite`.
    func injectDiskFull(atWrite write: Int) {
        diskFullAtWrite = max(1, write)
    }

    /// Test-only (PERSISTENCEKIT_SPEC B-2c): make the next pre-read of an
    /// upsert or an observed update fail as a full disk does.
    func injectDiskFullAtNextPreRead() {
        diskFullAtPreRead = true
    }

    /// Test-only (PERSISTENCEKIT_SPEC B-2c, B-36): make the next
    /// `withIndicesDropped` DROP or CREATE end the open transaction and fail
    /// with SQLite's own error. See `indexWindowStatementFailureInjected`.
    func injectIndexWindowStatementFailure() {
        indexWindowStatementFailureInjected = true
    }
    #endif
}
