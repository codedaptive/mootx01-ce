// GrantAuditLog.swift: an AuditLog that forwards to its base and throws on the sensitivityReadUnderGrant
// append for the one row it names.

import Foundation
import PersistenceKit
import SubstrateTypes

struct GrantAuditLog: AuditLog {
    enum Failed: Error { case append }
    let base: any AuditLog
    let failedID: UUID?
    func append(_ event: AuditEvent) async throws {
        if event.verb == "sensitivityReadUnderGrant" && event.rowId == failedID { throw Failed.append }
        try await base.append(event)
    }
    func appendBatch(_ events: [AuditEvent]) async throws { try await base.appendBatch(events) }
    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await base.iterate(after: after, rowID: rowID, limit: limit)
    }
    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] { try await base.eventsForRow(rowID) }
    func count() async throws -> Int { try await base.count() }
}
