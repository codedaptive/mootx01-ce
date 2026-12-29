// SQLiteBackend+DecodeAuditRow.swift
//
// The backend's decoding of one audit row.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Decode one audit row selected with auditReadColumns into an AuditEvent.
    ///
    /// UUID columns (event_id, estate_uuid, row_id) are stored as uppercase
    /// TEXT. An unparseable string means the row is corrupt; throw
    /// `.corruptStoredValue` rather than substituting a random UUID which
    /// would produce a valid-looking but fabricated audit record.
    func decodeAuditRow(_ stmt: SQLiteStatement) throws -> AuditEvent {
        let table = "_storagekit_audit"

        let eventIDStr = stmt.columnText(0) ?? ""
        guard let eventID = UUID(uuidString: eventIDStr) else {
            throw StorageError.corruptStoredValue(table: table, column: "event_id", storedText: eventIDStr)
        }
        // Reconstruct the HLC from the full-precision columns (physical_time,
        // logical_count, node_id at projection indices 17/18/19), NOT the packed `hlc`
        // column at index 1: HLC.packed truncates physicalTime to 40 bits, which
        // silently drops bit 40 for any post-2004 ms and makes a cold-rebuild
        // lastHLC disagree with the snapshot path (skipping newer tail events on
        // incremental hydration). The packed column is the PK dedup component only.
        let hlc = HLC(
            physicalTime: stmt.columnInt64(17),
            logicalCount: Int32(truncatingIfNeeded: stmt.columnInt64(18)),
            nodeID: Int32(truncatingIfNeeded: stmt.columnInt64(19))
        )

        let estateUUIDStr = stmt.columnText(2) ?? ""
        guard let estateUUID = UUID(uuidString: estateUUIDStr) else {
            throw StorageError.corruptStoredValue(table: table, column: "estate_uuid", storedText: estateUUIDStr)
        }

        let rowIdStr = stmt.columnText(3) ?? ""
        guard let rowId = UUID(uuidString: rowIdStr) else {
            throw StorageError.corruptStoredValue(table: table, column: "row_id", storedText: rowIdStr)
        }

        let verb = stmt.columnText(4) ?? ""

        let beforeBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)?
        if stmt.columnType(5) == SQLITE_NULL {
            beforeBitmaps = nil
        } else {
            beforeBitmaps = (stmt.columnInt64(5), stmt.columnInt64(6), stmt.columnInt64(7))
        }
        let afterBitmaps = (stmt.columnInt64(8), stmt.columnInt64(9), stmt.columnInt64(10))

        let beforeLattice: LatticeAnchor?
        if stmt.columnType(11) == SQLITE_NULL {
            beforeLattice = nil
        } else {
            beforeLattice = LatticeAnchor(
                udcCode: UInt64(bitPattern: stmt.columnInt64(11)),
                qidPointer: UInt64(bitPattern: stmt.columnInt64(12))
            )
        }
        let afterLattice = LatticeAnchor(
            udcCode: UInt64(bitPattern: stmt.columnInt64(13)),
            qidPointer: UInt64(bitPattern: stmt.columnInt64(14))
        )
        let actor = stmt.columnText(15) ?? ""
        // reason is nullable TEXT at column 16; nil when the event was recorded
        // without a caller-supplied reason (the common case).
        let reason: String? = stmt.columnType(16) == SQLITE_NULL ? nil : stmt.columnText(16)

        return AuditEvent(
            eventID: eventID,
            estateUuid: estateUUID,
            rowId: rowId,
            hlc: hlc,
            verb: verb,
            beforeBitmaps: beforeBitmaps,
            afterBitmaps: afterBitmaps,
            beforeLatticeAnchor: beforeLattice,
            afterLatticeAnchor: afterLattice,
            actor: actor,
            reason: reason
        )
    }
}
