import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging


final class PostgreSQLAuditLog: AuditLog, Sendable {
    let backend: PostgreSQLBackend
    let txn: PostgreSQLTransactionContext?

    init(backend: PostgreSQLBackend, txn: PostgreSQLTransactionContext? = nil) {
        self.backend = backend
        self.txn = txn
    }

    private func withConnection<T: Sendable>(_ block: @Sendable (PostgresConnection) async throws -> T) async throws -> T {
        if let txn { return try await txn.run(block) }
        let conn = try await backend.pool.acquire()
        do {
            let result = try await block(conn)
            await backend.pool.release(conn)
            return result
        } catch {
            await backend.pool.release(conn)
            throw error
        }
    }

    private static let auditColumns = """
        "event_id","hlc","physical_time","logical_count","node_id","estate_uuid","row_id","verb",\
        "before_adjective","before_operational","before_provenance",\
        "after_adjective","after_operational","after_provenance",\
        "before_lattice_anchor","after_lattice_anchor","before_lattice_qid","after_lattice_qid",\
        "actor","reason"
        """

    func append(_ event: AuditEvent) async throws {
        try await withConnection { conn in
            let bindings: [TypedValue] = [
                .text(event.eventID.uuidString),
                .int(Int64(bitPattern: event.hlc.packed)),
                .int(event.hlc.physicalTime),
                .int(Int64(event.hlc.logicalCount)),
                .int(Int64(event.hlc.nodeID)),
                .text(event.estateUuid.uuidString),
                .text(event.rowId.uuidString),
                .text(event.verb),
                event.beforeBitmaps.map { .int($0.adjective) } ?? .null,
                event.beforeBitmaps.map { .int($0.operational) } ?? .null,
                event.beforeBitmaps.map { .int($0.provenance) } ?? .null,
                .int(event.afterBitmaps.adjective),
                .int(event.afterBitmaps.operational),
                .int(event.afterBitmaps.provenance),
                event.beforeLatticeAnchor.map { .int(Int64(bitPattern: $0.udcCode)) } ?? .null,
                .int(Int64(bitPattern: event.afterLatticeAnchor.udcCode)),
                event.beforeLatticeAnchor.map { .int(Int64(bitPattern: $0.qidPointer)) } ?? .null,
                .int(Int64(bitPattern: event.afterLatticeAnchor.qidPointer)),
                .text(event.actor),
                event.reason.map { .text($0) } ?? .null
            ]
            let placeholders = (1...bindings.count).map { "$\($0)" }.joined(separator: ",")
            try await conn.executeDrained("""
                INSERT INTO "_storagekit_audit" (\(Self.auditColumns))
                VALUES (\(placeholders))
                ON CONFLICT ("event_id", "hlc") DO NOTHING
                """, bindings: bindings, logger: Logger(label: "pg.audit.append"))
        }
    }

    func appendBatch(_ events: [AuditEvent]) async throws {
        for e in events {
            try await append(e)
        }
    }

    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        var sql = "SELECT \(Self.auditColumns) FROM \"_storagekit_audit\""
        var conditions: [String] = []
        var bindings: [TypedValue] = []
        if let after {
            bindings.append(.int(after.physicalTime))
            bindings.append(.int(Int64(after.logicalCount)))
            bindings.append(.int(Int64(after.nodeID)))
            let n = bindings.count
            conditions.append("(\"physical_time\", \"logical_count\", \"node_id\") > ($\(n - 2), $\(n - 1), $\(n))")
        }
        if let rowID {
            bindings.append(.text(rowID.uuidString))
            conditions.append("\"row_id\" = $\(bindings.count)")
        }
        if !conditions.isEmpty {
            sql += " WHERE " + conditions.joined(separator: " AND ")
        }
        sql += " ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC LIMIT \(limit)"

        let _sql = sql
        let _bindings = bindings
        return try await withConnection { conn in
            let pgRows = try await conn.executeParameterized(_sql, bindings: _bindings, logger: Logger(label: "pg.audit.iter"))
            var out: [AuditEvent] = []
            for try await row in pgRows {
                out.append(try decodeAuditEvent(row))
            }
            return out
        }
    }

    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await iterate(after: nil, rowID: rowID, limit: 10_000)
    }

    func count() async throws -> Int {
        try await withConnection { conn in
            let pgRows = try await conn.executeParameterized(
                "SELECT COUNT(*) AS \"c\" FROM \"_storagekit_audit\"",
                bindings: [],
                logger: Logger(label: "pg.audit.count")
            )
            for try await row in pgRows {
                return Int(try decodeCount(row.makeRandomAccess()["c"], table: "_storagekit_audit", column: "COUNT(*)"))
            }
            return 0
        }
    }
}
