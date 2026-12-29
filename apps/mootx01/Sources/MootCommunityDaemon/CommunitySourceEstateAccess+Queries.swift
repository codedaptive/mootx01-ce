// CommunitySourceEstateAccess+Queries.swift
// Raw SQLCipher queries behind the identity reads: the open-handle guard, manifest keys, row counts and the schema-version encoding.

import Foundation
import SQLCipher
import MootDaemonProvider
import PersistenceKit
import PersistenceKitSQLite

extension CommunitySourceEstateAccess {

    // MARK: - Helpers

    /// Fail if there is no open connection.
    func requireOpen() throws -> OpaquePointer {
        guard let h = handle else {
            throw CommunityDaemonError.notOpen(estateURL)
        }
        return h
    }

    /// Read the identity block from an already-open `sqlite3*` handle.
    ///
    /// Used by both `readIdentity` (on the exclusive source connection) and
    /// `verifyReadOnlyOpen(destination:)` (on the read-only destination connection).
    func readIdentityFrom(_ h: OpaquePointer, url: URL) throws -> CensusIdentity {
        // Read estate_uuid — the estate's true identity.
        let estateUUIDString = try querySingleString(
            h, url: url,
            sql: "SELECT value FROM manifest WHERE key='estate_uuid' LIMIT 1;",
            field: "estate_uuid"
        )
        guard let estateUUID = UUID(uuidString: estateUUIDString) else {
            throw CommunityDaemonError.corruptManifest(
                url, "estate_uuid is not a valid UUID: \(estateUUIDString)"
            )
        }

        // Read schema_version — carried in the manifest as a human-readable
        // string (e.g. "1.1" for the LocusKit estate format version).
        // The CensusIdentity.schemaVersion is UInt64; we encode "major.minor"
        // as `(major << 16) | minor` for stable numeric comparison.
        let schemaVersionString = try querySingleString(
            h, url: url,
            sql: "SELECT value FROM manifest WHERE key='schema_version' LIMIT 1;",
            field: "schema_version"
        )
        let schemaVersion: UInt64 = try parseSchemaVersion(schemaVersionString, url: url)

        // Read anchor counts for receipt binding and post-copy verification.
        let drawerCount = try queryRowCount(h, url: url, table: "drawers")
        let kgFactCount = try queryRowCount(h, url: url, table: "kg_facts")

        return CensusIdentity(
            estateIdentifier: estateUUID,
            schemaVersion: schemaVersion,
            anchorCounts: ["drawers": drawerCount, "kg_facts": kgFactCount]
        )
    }

    /// Query a single string value using a prepared statement.
    ///
    /// Throws `CommunityDaemonError.missingManifestKey` if the query returns
    /// zero rows (a required manifest key is absent).
    private func querySingleString(
        _ h: OpaquePointer,
        url: URL,
        sql: String,
        field: String
    ) throws -> String {
        var stmt: OpaquePointer?
        let prepRc = sqlite3_prepare_v2(h, sql, -1, &stmt, nil)
        guard prepRc == SQLITE_OK, let s = stmt else {
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(prepRc, "prepare for \(field): \(msg)")
        }
        defer { sqlite3_finalize(s) }

        let stepRc = sqlite3_step(s)
        guard stepRc == SQLITE_ROW else {
            if stepRc == SQLITE_DONE {
                throw CommunityDaemonError.missingManifestKey(url, field)
            }
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(stepRc, "step for \(field): \(msg)")
        }

        guard let raw = sqlite3_column_text(s, 0) else {
            throw CommunityDaemonError.corruptManifest(url, "\(field) value is NULL")
        }
        return String(cString: raw)
    }

    /// Count rows in `table` using `COUNT(*)`.
    func queryRowCount(
        _ h: OpaquePointer,
        url: URL,
        table: String
    ) throws -> UInt64 {
        // SQLQuoting.identifier wraps `table` in double quotes and doubles any double
        // quote inside it, so a name that contains a quote names that table rather
        // than ending the identifier early. Names are still module-controlled, but
        // the statement is well formed for any name without an embedded NUL (the
        // statement is prepared with nByte -1, so it is read up to the first NUL).
        let sql = "SELECT COUNT(*) FROM \(SQLQuoting.identifier(table));"
        var stmt: OpaquePointer?
        let prepRc = sqlite3_prepare_v2(h, sql, -1, &stmt, nil)
        guard prepRc == SQLITE_OK, let s = stmt else {
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(prepRc, "prepare COUNT for \(table): \(msg)")
        }
        defer { sqlite3_finalize(s) }

        let stepRc = sqlite3_step(s)
        guard stepRc == SQLITE_ROW else {
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(stepRc, "step COUNT for \(table): \(msg)")
        }
        // sqlite3_column_int64 returns 0 for NULL; COUNT(*) never returns NULL.
        return UInt64(max(0, sqlite3_column_int64(s, 0)))
    }

    /// Parse a schema version string to UInt64.
    ///
    /// Accepts two formats:
    ///   - Plain integer (e.g. `"13"`) → returned as-is.
    ///   - "major.minor" (e.g. `"1.1"`) → encoded as `(major << 16) | minor`.
    ///     LocusKit's canonical manifest stores "1.1" as the estate-format version.
    private func parseSchemaVersion(_ s: String, url: URL) throws -> UInt64 {
        if let i = UInt64(s) {
            return i
        }
        let parts = s.split(separator: ".")
        if parts.count == 2, let major = UInt64(parts[0]), let minor = UInt64(parts[1]) {
            // Encode as (major << 16) | minor for stable ordering.
            // This encoding is used consistently across CommunitySourceEstateAccess
            // instances so cross-instance comparisons are meaningful.
            return (major << 16) | minor
        }
        throw CommunityDaemonError.corruptManifest(url, "unparseable schema_version: \(s)")
    }
}
