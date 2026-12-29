import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

enum PostgreSQLConnectionSecretRedactionFixtures {
    static func withRole(
        in cs: String, body: (String) async throws -> Void
    ) async throws {
        let role = "moot-pw-" + String(format: "%08x", UInt32.random(in: .min ... .max))
        _ = try await PostgreSQLTestDatabase.strings(
            "CREATE ROLE \"\(role)\" LOGIN PASSWORD 'p@ss:w/rd'", in: cs)
        do {
            var components = try #require(URLComponents(string: cs))
            components.percentEncodedUser = role.replacingOccurrences(of: "-", with: "%2D")
            components.percentEncodedPassword = "p%40ss%3Aw%2Frd"
            components.percentEncodedPath = "/p%40ss%3Aw%2Frd"
            try await body(try #require(components.string))
        } catch {
            _ = try await PostgreSQLTestDatabase.strings("DROP ROLE \"\(role)\"", in: cs)
            throw error
        }
        _ = try await PostgreSQLTestDatabase.strings("DROP ROLE \"\(role)\"", in: cs)
    }

    static func openFailure(_ url: String) async throws -> any Error {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1)
        ))
        var failure: (any Error)?
        do {
            try await storage.open(schema: SchemaDeclaration(kitID: "ConnectionStringKit", version: 1, tables: []))
        } catch {
            failure = error
        }
        await storage.close()
        return try #require(failure, "open unexpectedly succeeded")
    }

    static func checkServerError(_ encoded: String) async throws {
        let error = try await openFailure(encoded)
        try #require(error is StorageError, "the open error is not a StorageError")
        for text in [String(describing: error), String(reflecting: error)] {
            try #require(!text.contains("p@ss:w/rd"), "error carries the decoded password")
            try #require(!text.contains("p%40ss%3Aw%2Frd"), "error carries the encoded password")
            try #require(!text.contains(encoded), "error carries the URL")
            try #require(text.contains("[REDACTED]"), "error omits [REDACTED]")
            try #require(text.contains("does not exist"), "error omits the server's reason")
            try #require(
                text.contains("[REDACTED]\" does not exist") || text.contains("[REDACTED]\\\" does not exist"),
                "error omits the redacted database name and server's reason")
        }
    }
}
