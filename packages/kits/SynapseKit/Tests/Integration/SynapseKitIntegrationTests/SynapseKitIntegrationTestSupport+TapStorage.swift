// SynapseKitIntegrationTestSupport+TapStorage.swift
//
// Shadow mutation transaction: the storage over `TappedRows`
// (SynapseKitIntegrationTestSupport+TappedRows.swift), and the plain, tapped and prepared storages.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

/// Plain storage whose row stores, the storage-level one and each
/// transaction block's, go through one tap that counts their row calls: a
/// reference-type Storage, as a shadow mutation transaction needs.
final class TapStorage: Storage, Sendable {
    let backing: any Storage
    let tap = RowTap()

    init(backing: any Storage) {
        self.backing = backing
    }

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { TappedRows(backing: backing.rowStore, tap: tap) }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { backing.observer }

    func open(schema: SchemaDeclaration) async throws { try await backing.open(schema: schema) }
    func close() async { await backing.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await backing.transaction(isolation: isolation) { txn in
            try await block(DecoratedTransaction(rowStore: TappedRows(backing: txn.rowStore, tap: tap), base: txn))
        }
    }

    func currentSchemaVersion() async throws -> Int { try await backing.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await backing.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await backing.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await backing.migrate(to: schema) }
}

func plainStorage(_ backend: ShadowMutationBackend) throws -> any Storage {
    switch backend {
    case .sqlite: return try makeScratchStorage()
    case .inMemory: return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }
}

/// Wrapped storage with the vector, claims and caller schemas, and the
/// caller's token at 0.
func openTap(_ backend: ShadowMutationBackend) async throws -> TapStorage {
    try await prepare(TapStorage(backing: try plainStorage(backend)))
}

func prepare(_ tap: TapStorage) async throws -> TapStorage {
    try await tap.open(schema: VectorStore.schemaDeclaration)
    try await tap.migrate(to: VectorRepresentationClaims.schemaDeclaration)
    try await tap.migrate(to: Fixture.callerSchema)
    try await tap.backing.rowStore.upsert(
        table: "caller_tokens", values: ["name": .text("corpus"), "value": .int(0)], conflictColumns: ["name"])
    return tap
}
