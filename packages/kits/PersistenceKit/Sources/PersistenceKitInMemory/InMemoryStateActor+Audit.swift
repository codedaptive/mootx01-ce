// InMemoryStateActor+Audit.swift
//
// Audit operations on the state actor.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func appendAudit(_ event: AuditEvent) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        let record = AuditEventRecord(event: event)
        if !state.auditEvents.contains(where: { $0.key == record.key }) {
            state.auditEvents.append(record)
        }
        state.auditTableExists = true
    }

    func appendAuditBatch(_ events: [AuditEvent]) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        for event in events {
            let record = AuditEventRecord(event: event)
            if !state.auditEvents.contains(where: { $0.key == record.key }) {
                state.auditEvents.append(record)
            }
        }
        if !events.isEmpty { state.auditTableExists = true }
    }

    func iterateAudit(after: HLC?, rowID: UUID?, limit: Int) -> [AuditEvent] {
        var events = state.auditEvents.map { $0.event }
        if let after { events = events.filter { $0.hlc > after } }
        if let rowID { events = events.filter { $0.rowId == rowID } }
        events.sort { $0.hlc < $1.hlc }
        return Array(events.prefix(limit))
    }

    func auditEventsForRow(_ rowID: UUID) -> [AuditEvent] {
        state.auditEvents
            .map { $0.event }
            .filter { $0.rowId == rowID }
            .sorted { $0.hlc < $1.hlc }
    }

    func auditCount() -> Int { state.auditEvents.count }
}
