// SQLiteBackend+CreateAuditChronoIndexes.swift
//
// Creates the audit indexes on the full-precision HLC columns, the order every
// audit read uses. Runs on open and on migrate, after the HLC columns are
// added and backfilled, so an index dropped for a rebuild comes back.

import PersistenceKit

extension SQLiteBackend {

    /// Create `_storagekit_audit_row_chrono` and `_storagekit_audit_chrono` if
    /// absent. Does nothing when `main` holds no `_storagekit_audit` base
    /// table. Every SQLite error propagates.
    package func createAuditChronoIndexes() throws {
        guard try mainHasBaseTable("_storagekit_audit") else { return }
        try connection.exec(SQLiteSchema.auditIndexSQL)
        try connection.exec(SQLiteSchema.auditHLCIndexSQL)
    }
}
