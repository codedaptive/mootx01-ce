// SQLiteBackend+AuditReads.swift
//
// The backend's audit reads.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // Stable decoder projection, independent of the table's physical order.
    // Rust-created estates place the HLC components before estate_uuid and
    // interleave before/after lattice columns differently from Swift's DDL.
    // SELECT * would therefore interpret physical_time as estate_uuid.
    private static let auditReadColumns = """
        "event_id", "hlc", "estate_uuid", "row_id", "verb",
        "before_adj", "before_op", "before_pv", "after_adj", "after_op", "after_pv",
        "before_udc", "before_qid", "after_udc", "after_qid", "actor", "reason",
        "physical_time", "logical_count", "node_id"
        """

    func iterateAudit(after: HLC?, rowID: UUID?, limit: Int) throws -> [AuditEvent] {
        var sql = "SELECT \(Self.auditReadColumns) FROM \"_storagekit_audit\""
        var conditions: [String] = []
        var bindings: [TypedValue] = []
        if let after {
            // Cursor and ORDER BY key on the full-precision HLC columns, NOT
            // the packed `hlc` column: HLC order is (physicalTime, logical,
            // node) but the packed integer's field order is (node, logical,
            // physical), so packed-integer comparison can put an event after a
            // later write from a lower node, or from the same node with a
            // lower logical count.
            // The packed column stays as the PK dedup component only.
            // Row-value comparison keeps the cursor exclusive across ties.
            conditions.append(
                "(\"physical_time\", \"logical_count\", \"node_id\") > (?, ?, ?)")
            bindings.append(.int(after.physicalTime))
            bindings.append(.int(Int64(after.logicalCount)))
            bindings.append(.int(Int64(after.nodeID)))
        }
        if let rowID {
            conditions.append("\"row_id\" = ?")
            bindings.append(.text(rowID.uuidString))
        }
        if !conditions.isEmpty {
            sql += " WHERE " + conditions.joined(separator: " AND ")
        }
        sql += " ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC LIMIT \(limit)"

        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }

        var events: [AuditEvent] = []
        while try stmt.step() {
            // decodeAuditRow throws StorageError.corruptStoredValue when a UUID
            // column cannot be parsed. The error propagates so callers know a
            // specific audit row is unreadable rather than receiving a fabricated
            // event with a randomly-generated ID.
            events.append(try decodeAuditRow(stmt))
        }
        return events
    }

    func auditEventsForRow(_ rowID: UUID) throws -> [AuditEvent] {
        // Chronological (full-precision HLC) order — see iterateAudit for why
        // the packed `hlc` column must not be the ordering key.
        let stmt = try connection.prepare("""
            SELECT \(Self.auditReadColumns) FROM "_storagekit_audit" WHERE "row_id" = ?
            ORDER BY "physical_time" ASC, "logical_count" ASC, "node_id" ASC
            """)
        defer { stmt.finalize() }
        try stmt.bind(.text(rowID.uuidString), at: 1)
        var events: [AuditEvent] = []
        while try stmt.step() {
            events.append(try decodeAuditRow(stmt))
        }
        return events
    }

    func auditCount() throws -> Int {
        let stmt = try connection.prepare("SELECT COUNT(*) FROM \"_storagekit_audit\"")
        defer { stmt.finalize() }
        guard try stmt.step() else { return 0 }
        return Int(stmt.columnInt64(0))
    }
}
