import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

struct PostgreSQLConnectionSecretRedactionIntegrationTests {
    @Test(.freshPostgreSQLDatabase)
    func openErrorCarriesNoCredentialOverTLS() async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLConnectionSecretRedactionFixtures.withRole(in: cs) { encoded in
            try await PostgreSQLConnectionSecretRedactionFixtures.checkServerError(encoded)
        }
    }

    @Test(.freshPostgreSQLDatabase)
    func openErrorCarriesNoCredentialOverPlaintext() async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLConnectionSecretRedactionFixtures.withRole(in: cs) { encoded in
            try await #expect(processExitsWith: .success) { [encoded = encoded as String] in
                setenv("ARIA_MCP_POSTGRES_TLS", "disable", 1)
                try await PostgreSQLConnectionSecretRedactionFixtures.checkServerError(encoded)
            }
        }
    }

    @Test
    func openErrorWithoutServerMessageKeepsItsCause() async throws {
        let url = "postgresql://moot:p%40ss%3Aw%2Frd@127.0.0.1:1/p%40ss%3Aw%2Frd"
        let error = try await PostgreSQLConnectionSecretRedactionFixtures.openFailure(url)
        #expect(error is StorageError)
        for text in [String(describing: error), String(reflecting: error)] {
            #expect(!text.contains("p@ss:w/rd"))
            #expect(!text.contains("p%40ss%3Aw%2Frd"))
            #expect(!text.contains(url))
            #expect(text.contains("PostgreSQL connect failed: "))
            #expect(!text.contains("Generic description"))
            #expect(text.lowercased().contains("refused"))
        }
    }

    @Test
    func openErrorWithSecretInUnresolvableHostRedactsItsCause() async throws {
        let url = "postgresql://moot:s3cretpw@s3cretpw.invalid:5432/estate"
        let error = try await PostgreSQLConnectionSecretRedactionFixtures.openFailure(url)
        #expect(error is StorageError)
        for text in [String(describing: error), String(reflecting: error)] {
            #expect(!text.contains("s3cretpw"))
            #expect(!text.contains(url))
            #expect(text.contains("PostgreSQL connect failed: "))
            #expect(text.contains("[REDACTED].invalid"))
        }
    }
}
