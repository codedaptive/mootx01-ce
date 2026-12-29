import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

extension PostgreSQLAuditLayoutTests {
    @Test func crossPortAuditStep() async throws {
        let env = ProcessInfo.processInfo.environment
        guard let url = env["PK_AUDIT_CROSS_URL"], let stepText = env["PK_AUDIT_CROSS_STEP"],
              let step = Int64(stepText) else { return }
        #expect(step % 2 == 0, "Swift takes the even steps")
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.schema)
            let expected = (1..<step).map(Self.crossPortEvent)
            #expect(fields(try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 100)) == fields(expected))
            if let first = expected.first {
                #expect(fields(try await storage.auditLog.eventsForRow(first.rowId)) == fields(expected))
                #expect(fields(try await storage.auditLog.iterate(after: first.hlc, rowID: nil, limit: 100))
                        == fields(Array(expected.dropFirst())))
            }
            try await storage.auditLog.append(Self.crossPortEvent(step))
        }
    }
}
