import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    /// The underlying text of the `StorageError.backendError` that `body` throws,
    /// or nil when it returns. Any other error records an issue, even if its text
    /// contains the SQLite message the caller expects.
    func backendFailure<T>(_ body: () async throws -> T) async -> String? {
        do {
            _ = try await body()
            return nil
        } catch StorageError.backendError(underlying: let underlying) {
            return underlying
        } catch {
            Issue.record("expected StorageError.backendError, got \(error)")
            return "not a backendError: \(error)"
        }
    }

    /// Text for a failure message: the failure, or a note that the call returned.
    func describe(_ failure: String?) -> String {
        failure ?? "no error (the call returned)"
    }
}
