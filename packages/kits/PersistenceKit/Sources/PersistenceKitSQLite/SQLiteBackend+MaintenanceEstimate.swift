// SQLiteBackend+MaintenanceEstimate.swift
//
// The backend's reclaimable-bytes estimate.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Freelist pages × page size, plus the WAL file's current size — the
    /// filesystem bytes a checkpoint + VACUUM pass would release. Read-only
    /// (two PRAGMAs + one file stat); safe for status polling.
    func maintenanceEstimatedReclaimableBytes() throws -> Int64 {
        let pageSize = try pragmaInt64("page_size")
        let freelist = try pragmaInt64("freelist_count")
        return freelist * pageSize + walFileBytes()
    }
}
