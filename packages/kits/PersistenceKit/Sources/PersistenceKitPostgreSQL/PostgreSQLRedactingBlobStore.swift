import Foundation
import PersistenceKit

final class PostgreSQLRedactingBlobStore: BlobStore, Sendable {
    let inner: any BlobStore
    let forms: PostgresSecretForms

    init(inner: any BlobStore, forms: PostgresSecretForms) {
        self.inner = inner
        self.forms = forms
    }

    func put(key: BlobKey, bytes: Data) async throws {
        try await withPostgresRedaction(forms) { try await inner.put(key: key, bytes: bytes) }
    }

    func get(key: BlobKey) async throws -> Data? {
        try await withPostgresRedaction(forms) { try await inner.get(key: key) }
    }

    func delete(key: BlobKey) async throws {
        try await withPostgresRedaction(forms) { try await inner.delete(key: key) }
    }

    func exists(key: BlobKey) async throws -> Bool {
        try await withPostgresRedaction(forms) { try await inner.exists(key: key) }
    }

    func size(key: BlobKey) async throws -> Int? {
        try await withPostgresRedaction(forms) { try await inner.size(key: key) }
    }

    func listKeys() async throws -> [BlobKey] {
        try await withPostgresRedaction(forms) { try await inner.listKeys() }
    }
}
