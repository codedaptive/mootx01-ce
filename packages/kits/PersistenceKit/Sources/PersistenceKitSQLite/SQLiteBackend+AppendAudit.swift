// SQLiteBackend+AppendAudit.swift
//
// The backend's audit appends.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - Audit operations

    func appendAuditEvent(_ event: AuditEvent) throws {
        let stmt = try connection.prepare("""
            INSERT INTO "_storagekit_audit"
              ("event_id", "hlc", "estate_uuid", "row_id", "verb",
               "before_adj", "before_op", "before_pv",
               "after_adj", "after_op", "after_pv",
               "before_udc", "before_qid", "after_udc", "after_qid",
               "actor", "reason",
               "physical_time", "logical_count", "node_id")
            VALUES (?, ?, ?, ?, ?,
                    ?, ?, ?,
                    ?, ?, ?,
                    ?, ?, ?, ?,
                    ?, ?,
                    ?, ?, ?)
            ON CONFLICT("event_id", "hlc") DO NOTHING
            """)
        defer { stmt.finalize() }
        try stmt.bind(.text(event.eventID.uuidString), at: 1)
        try stmt.bind(.int(Int64(bitPattern: event.hlc.packed)), at: 2)
        try stmt.bind(.text(event.estateUuid.uuidString), at: 3)
        try stmt.bind(.text(event.rowId.uuidString), at: 4)
        try stmt.bind(.text(event.verb), at: 5)
        if let bb = event.beforeBitmaps {
            try stmt.bind(.int(bb.adjective), at: 6)
            try stmt.bind(.int(bb.operational), at: 7)
            try stmt.bind(.int(bb.provenance), at: 8)
        } else {
            try stmt.bind(.null, at: 6)
            try stmt.bind(.null, at: 7)
            try stmt.bind(.null, at: 8)
        }
        try stmt.bind(.int(event.afterBitmaps.adjective), at: 9)
        try stmt.bind(.int(event.afterBitmaps.operational), at: 10)
        try stmt.bind(.int(event.afterBitmaps.provenance), at: 11)
        if let bla = event.beforeLatticeAnchor {
            try stmt.bind(.int(Int64(bitPattern: bla.udcCode)), at: 12)
            try stmt.bind(.int(Int64(bitPattern: bla.qidPointer)), at: 13)
        } else {
            try stmt.bind(.null, at: 12)
            try stmt.bind(.null, at: 13)
        }
        try stmt.bind(.int(Int64(bitPattern: event.afterLatticeAnchor.udcCode)), at: 14)
        try stmt.bind(.int(Int64(bitPattern: event.afterLatticeAnchor.qidPointer)), at: 15)
        try stmt.bind(.text(event.actor), at: 16)
        // reason is nullable TEXT; NULL when the caller supplied no reason.
        if let reason = event.reason {
            try stmt.bind(.text(reason), at: 17)
        } else {
            try stmt.bind(.null, at: 17)
        }
        // Full-precision HLC columns. The packed `hlc` column (bound at 2) is
        // the PK dedup component only, and it truncates physicalTime to 40
        // bits (HLC.packed masks & 0xFF_FFFF_FFFF) — lossy for any post-2004 ms.
        // These three columns store the HLC losslessly, so decodeAuditRow
        // reconstructs the exact HLC instead of the truncated packed form (the
        // packed form drops bit 40 on incremental hydration).
        try stmt.bind(.int(event.hlc.physicalTime), at: 18)
        try stmt.bind(.int(Int64(event.hlc.logicalCount)), at: 19)
        try stmt.bind(.int(Int64(event.hlc.nodeID)), at: 20)
        _ = try stmt.step()
    }

    func appendAuditBatch(_ events: [AuditEvent]) throws {
        for event in events {
            try appendAuditEvent(event)
        }
    }
}
