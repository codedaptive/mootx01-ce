// CommunitySourceEstateAccess+ReadIdentity.swift
// SourceEstateAccess.readIdentity() and the test-visible row count over the open exclusive handle.

import Foundation
import MootDaemonProvider

extension CommunitySourceEstateAccess {

    /// Read the estate's identity from the manifest table.
    ///
    /// Queries:
    ///   - `manifest WHERE key='estate_uuid'` → UUID
    ///   - `manifest WHERE key='schema_version'` → version string
    ///   - `COUNT(*) FROM drawers` → anchor count
    ///   - `COUNT(*) FROM kg_facts` → anchor count
    ///
    /// Fails closed if any required field is absent or malformed.
    public func readIdentity() async throws -> CensusIdentity {
        let h = try requireOpen()
        return try readIdentityFrom(h, url: estateURL)
    }

    /// Count the rows in `table` over the open exclusive handle.
    ///
    /// This is the test-visible entry for counting rows in a named table. It runs
    /// the same `queryRowCount` helper that `readIdentityFrom` uses for its anchor
    /// counts; `readIdentityFrom` keeps calling that helper directly and
    /// does not route through this method.
    ///
    /// `table` is quoted as an SQL identifier by `queryRowCount`, so a name that
    /// contains a double quote is looked up as written. Callers still pass
    /// module-controlled names.
    ///
    /// Throws `CommunityDaemonError.notOpen` when no exclusive handle is held, and
    /// `CommunityDaemonError.sqliteError` when the count query fails to prepare or step.
    func rowCount(table: String) throws -> UInt64 {
        let h = try requireOpen()
        return try queryRowCount(h, url: estateURL, table: table)
    }
}
