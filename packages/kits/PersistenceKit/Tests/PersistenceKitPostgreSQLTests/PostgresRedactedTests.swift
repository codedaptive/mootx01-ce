import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitPostgreSQL

struct PostgresRedactedTests {
    @Test(arguments: PostgresRedactionRow.allCases)
    func postgresRedactedReplacesEverySecretForm(row: PostgresRedactionRow) {
        let forms = PostgresSecretForms(connectionString: redactionConnectionString)
        let output = postgresRedacted(row.input, forms)
        let matches = row.matches(output)
        let carriesPassword = String(reflecting: output).contains("s3cretPW")
        #expect(matches, "\(row.rawValue): redacted error differs from the expected one")
        #expect(!carriesPassword, "\(row.rawValue): redacted error carries the password")
    }

    @Test(arguments: RedactingRowStoreCall.allCases)
    func redactingRowStoreThrowsTheRedactedError(call: RedactingRowStoreCall) async {
        let forms = PostgresSecretForms(connectionString: redactionConnectionString)
        let store = PostgreSQLRedactingRowStore(inner: SecretThrowingRowStore(), forms: forms)
        do {
            try await call.run(on: store)
            Issue.record("\(call): the stand-in store always throws")
        } catch {
            let redacted = (error as? StorageError)
                == .backendUnavailable(reason: "auth failed for moot_user:[REDACTED] at [REDACTED]")
            #expect(redacted, "\(call): decorator did not throw the redacted error")
        }
    }
}
