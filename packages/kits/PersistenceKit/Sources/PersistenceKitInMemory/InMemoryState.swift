// InMemoryState.swift

import Foundation
import PersistenceKit
import SubstrateTypes

struct InMemoryState: Sendable {
    /// Global maximum schema version across all kits (for no-arg `currentSchemaVersion()`).
    var schemaVersion: Int = 0
    /// The schema-version ledger: per-kit versions (for `currentSchemaVersion(for:)`
    /// and `schemaLedgerVersion(for:)`). nil means the ledger is absent, as on a
    /// never-opened instance; `open` and `migrate` set it to a map once validation
    /// passes, and an empty map is a present ledger with no rows. Part of the
    /// whole-state snapshot, so a transaction rollback restores absence too.
    var kitSchemaVersions: [String: Int]? = nil
    var schemaDeclaration: SchemaDeclaration? = nil
    var tables: [String: InMemoryTable] = [:]
    // Virtual tables survive their last value. Keeping existence in this snapshot
    // makes rollback restore materialization as well as contents, without a ledger.
    var blobTableExists = false
    var auditTableExists = false
    var blobs: [BlobKey: Data] = [:]
    var auditEvents: [AuditEventRecord] = []
}
