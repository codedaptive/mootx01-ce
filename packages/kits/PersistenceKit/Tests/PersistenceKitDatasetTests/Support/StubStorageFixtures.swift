// StubStorageFixtures.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Minimal Storage conformer for default-throw test

/// A `Storage` conformer that does NOT override `datasetStore`, so it
/// inherits the protocol-extension default:
///     `throw StorageError.featureGated(feature: "datasetStore")`
///
/// Only `configuration` is meaningful. Every other member uses
/// `fatalError` — the test only accesses `datasetStore` so they are
/// never called. `Never` (the `fatalError` return type) satisfies any
/// protocol existential return type in Swift.
struct StubStorage: Storage {
    let configuration = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    var rowStore: any RowStore { fatalError("stub — test must not call rowStore") }
    var blobStore: any BlobStore { fatalError("stub — test must not call blobStore") }
    var auditLog: any AuditLog { fatalError("stub — test must not call auditLog") }
    var observer: any StorageObserver { fatalError("stub — test must not call observer") }
    func open(schema: SchemaDeclaration) async throws {}
    func close() async {}
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T { fatalError("stub — test must not call transaction") }
    func currentSchemaVersion() async throws -> Int { 0 }
    func currentSchemaVersion(for kitID: String) async throws -> Int { 0 }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome { .noRow }
    func migrate(to schema: SchemaDeclaration) async throws {}
    // `datasetStore` NOT overridden: inherits protocol-extension default.
}
