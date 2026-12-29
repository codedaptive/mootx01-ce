import Foundation
import PersistenceKit
import SubstrateTypes

final class PostgreSQLRedactingAuditLog: AuditLog, Sendable {
    let inner: any AuditLog
    let forms: PostgresSecretForms

    init(inner: any AuditLog, forms: PostgresSecretForms) {
        self.inner = inner
        self.forms = forms
    }

    func append(_ event: AuditEvent) async throws {
        try await withPostgresRedaction(forms) { try await inner.append(event) }
    }

    func appendBatch(_ events: [AuditEvent]) async throws {
        try await withPostgresRedaction(forms) { try await inner.appendBatch(events) }
    }

    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await withPostgresRedaction(forms) { try await inner.iterate(after: after, rowID: rowID, limit: limit) }
    }

    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await withPostgresRedaction(forms) { try await inner.eventsForRow(rowID) }
    }

    func count() async throws -> Int {
        try await withPostgresRedaction(forms) { try await inner.count() }
    }
}
