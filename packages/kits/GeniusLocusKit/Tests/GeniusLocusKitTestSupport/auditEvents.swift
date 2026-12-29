import PersistenceKit
import SubstrateTypes

package let cannedKey = "fixture-jev-key-NOT-REAL-7f3a9c"

package func auditEvents(_ storage: any Storage) async throws -> [AuditEvent] {
    try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 1_000)
}
