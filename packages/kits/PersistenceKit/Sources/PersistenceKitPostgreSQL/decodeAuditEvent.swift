// decodeAuditEvent.swift
//
// Decodes one PostgreSQL row of _storagekit_audit for PostgreSQLAuditLog.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// Decode one PostgreSQL row of `_storagekit_audit` into an AuditEvent,
/// throwing on any parse failure.
///
/// Required columns (`event_id`, the HLC columns, `estate_uuid`, `row_id`,
/// `verb`, `actor`, the after-state bitmaps and lattice anchor) are decoded
/// with `try`, so a corrupt or missing field surfaces as a thrown error
/// rather than silently dropping the event; an id that is not UUID text
/// throws `corruptStoredValue`. The HLC is read from the full-precision split
/// columns, not unpacked from `hlc`, which is lossy. The optional
/// before-state bitmap and lattice anchor columns and the nullable `reason`
/// decode as optionals: SQL NULL is "no before-state" / "no caller reason",
/// and any other decode failure throws, never reads as absent
/// (PERSISTENCEKIT_SPEC I-3a).
func decodeAuditEvent(_ row: PostgresRow) throws -> AuditEvent {
    let access = row.makeRandomAccess()
    func uuidColumn(_ column: String) throws -> UUID {
        let text: String = try access[column].decode(String.self, context: .default)
        guard let id = UUID(uuidString: text) else {
            throw StorageError.corruptStoredValue(table: "_storagekit_audit", column: column, storedText: text)
        }
        return id
    }
    let eventID = try uuidColumn("event_id")
    let estateUuid = try uuidColumn("estate_uuid")
    let rowId = try uuidColumn("row_id")
    let physical: Int64 = try access["physical_time"].decode(Int64.self, context: .default)
    let logical: Int64 = try access["logical_count"].decode(Int64.self, context: .default)
    let node: Int64 = try access["node_id"].decode(Int64.self, context: .default)
    let verb: String = try access["verb"].decode(String.self, context: .default)
    let actor: String = try access["actor"].decode(String.self, context: .default)
    let afterAdj: Int64 = try access["after_adjective"].decode(Int64.self, context: .default)
    let afterOp: Int64 = try access["after_operational"].decode(Int64.self, context: .default)
    let afterProv: Int64 = try access["after_provenance"].decode(Int64.self, context: .default)
    let afterUdc: Int64 = try access["after_lattice_anchor"].decode(Int64.self, context: .default)
    let afterQid: Int64 = try access["after_lattice_qid"].decode(Int64.self, context: .default)

    // Optional bitmap fields: NULL is the before-state sentinel. They read
    // through `decodeCell`, so a value that does not decode, or a server type
    // other than BIGINT, throws instead of reading as "no before-state".
    func optionalBigint(_ column: String) throws -> Int64? {
        guard case .int(let value) = try decodeCell(access[column], type: .int,
                                                    table: "_storagekit_audit", column: column) else { return nil }
        return value
    }
    let beforeAdj = try optionalBigint("before_adjective")
    let beforeOp = try optionalBigint("before_operational")
    let beforeProv = try optionalBigint("before_provenance")
    let beforeBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)?
    if let ba = beforeAdj, let bo = beforeOp, let bp = beforeProv {
        beforeBitmaps = (ba, bo, bp)
    } else {
        beforeBitmaps = nil
    }
    let beforeUdc = try optionalBigint("before_lattice_anchor")
    let beforeQid = try optionalBigint("before_lattice_qid")
    let beforeAnchor: LatticeAnchor?
    if let u = beforeUdc, let q = beforeQid {
        beforeAnchor = LatticeAnchor(udcCode: UInt64(bitPattern: u), qidPointer: UInt64(bitPattern: q))
    } else {
        beforeAnchor = nil
    }
    // reason is nullable TEXT; nil when the event was recorded without a caller-supplied reason.
    let reason: String?
    if case .text(let text) = try decodeCell(access["reason"], type: .text, table: "_storagekit_audit", column: "reason") {
        reason = text
    } else {
        reason = nil
    }

    let hlc = HLC(physicalTime: physical,
                  logicalCount: Int32(truncatingIfNeeded: logical),
                  nodeID: Int32(truncatingIfNeeded: node))

    return AuditEvent(
        eventID: eventID,
        estateUuid: estateUuid,
        rowId: rowId,
        hlc: hlc,
        verb: verb,
        beforeBitmaps: beforeBitmaps,
        afterBitmaps: (afterAdj, afterOp, afterProv),
        beforeLatticeAnchor: beforeAnchor,
        afterLatticeAnchor: LatticeAnchor(udcCode: UInt64(bitPattern: afterUdc), qidPointer: UInt64(bitPattern: afterQid)),
        actor: actor,
        reason: reason
    )
}
