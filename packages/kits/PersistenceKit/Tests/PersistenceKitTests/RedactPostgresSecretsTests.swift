import Foundation
import Testing
@testable import PersistenceKit

private struct RedactionFixture: Decodable {
    struct Vector: Decodable {
        let name: String
        let connection_string: String
        let text: String
        let expected: String
    }
    let vectors: [Vector]
}

private struct HostFixture: Decodable {
    struct Vector: Decodable {
        let name: String
        let connection_string: String
        let expected: String
    }
    let vectors: [Vector]
}

private func conformanceData(_ name: String) throws -> Data {
    let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .appendingPathComponent("../Conformance/\(name)")
        .standardizedFileURL
    return try Data(contentsOf: url)
}

struct RedactPostgresSecretsTests {
    @Test
    func sharedVectors() throws {
        let fixture = try JSONDecoder().decode(
            RedactionFixture.self, from: conformanceData("redact_postgres_secrets_vectors.json"))
        #expect(fixture.vectors.count == 36)
        for vector in fixture.vectors {
            let output = redactPostgresSecrets(vector.text, connectionString: vector.connection_string)
            #expect(output == vector.expected, "\(vector.name)")
        }
    }

    @Test(arguments: [String?.none, .some("")])
    func withoutConnectionString(connectionString: String?) {
        #expect(redactPostgresSecrets("connection refused", connectionString: connectionString) == "connection refused")
    }

    @Test
    func configurationHostVectors() throws {
        let fixture = try JSONDecoder().decode(
            HostFixture.self, from: conformanceData("postgres_configuration_host_vectors.json"))
        #expect(!fixture.vectors.isEmpty)
        for vector in fixture.vectors {
            #expect(postgresConfigurationHost(vector.connection_string) == vector.expected, "\(vector.name)")
        }
    }

    @Test
    func storageErrorRedactsEveryStringField() {
        let forms = PostgresSecretForms(connectionString: "postgres://u:s3cretPW@h/db")
        let rows: [(StorageError, StorageError)] = [
            (.notAPersistenceKitStore(location: "a s3cretPW"), .notAPersistenceKitStore(location: "a [REDACTED]")),
            (.backendUnavailable(reason: "a s3cretPW"), .backendUnavailable(reason: "a [REDACTED]")),
            (.migrationFailed(version: 7, reason: "a s3cretPW"), .migrationFailed(version: 7, reason: "a [REDACTED]")),
            (.frozenSchemaRequiresMigration(kitID: "a s3cretPW", storedVersion: 2, declaredVersion: 4),
             .frozenSchemaRequiresMigration(kitID: "a [REDACTED]", storedVersion: 2, declaredVersion: 4)),
            (.constraintViolation(detail: "a s3cretPW"), .constraintViolation(detail: "a [REDACTED]")),
            (.transactionConflict(detail: "a s3cretPW"), .transactionConflict(detail: "a [REDACTED]")),
            (.transactionEnded(detail: "a s3cretPW"), .transactionEnded(detail: "a [REDACTED]")),
            (.typeMismatch(column: "a s3cretPW", expected: .json, actual: "b s3cretPW"),
             .typeMismatch(column: "a [REDACTED]", expected: .json, actual: "b [REDACTED]")),
            (.rowNotFound(table: "a s3cretPW", key: "b s3cretPW"),
             .rowNotFound(table: "a [REDACTED]", key: "b [REDACTED]")),
            (.duplicateKey(table: "a s3cretPW", key: "b s3cretPW"),
             .duplicateKey(table: "a [REDACTED]", key: "b [REDACTED]")),
            (.invalidQuery(detail: "a s3cretPW"), .invalidQuery(detail: "a [REDACTED]")),
            (.appendOnlyViolation(table: "a s3cretPW"), .appendOnlyViolation(table: "a [REDACTED]")),
            (.backendError(underlying: "a s3cretPW"), .backendError(underlying: "a [REDACTED]")),
            (.corruptStoredValue(table: "a s3cretPW", column: "b s3cretPW", storedText: "c s3cretPW"),
             .corruptStoredValue(table: "a [REDACTED]", column: "b [REDACTED]", storedText: "c [REDACTED]")),
            (.invalidConfiguration(reason: "a s3cretPW"), .invalidConfiguration(reason: "a [REDACTED]")),
            (.featureGated(feature: "a s3cretPW"), .featureGated(feature: "a [REDACTED]")),
            (.invalidIdentifier(name: "a s3cretPW"), .invalidIdentifier(name: "a [REDACTED]")),
            (.undeclaredColumn(table: "a s3cretPW", column: "b s3cretPW"),
             .undeclaredColumn(table: "a [REDACTED]", column: "b [REDACTED]")),
            (.schemaMismatch(expected: 1, actual: 2), .schemaMismatch(expected: 1, actual: 2)),
        ]
        for (index, row) in rows.enumerated() {
            #expect(row.0.redactingPostgresSecrets(forms) == row.1, "row \(index)")
        }
    }
}
