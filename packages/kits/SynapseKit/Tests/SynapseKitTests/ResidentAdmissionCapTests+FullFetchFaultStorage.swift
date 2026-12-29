// ResidentAdmissionCapTests+FullFetchFaultStorage.swift
//
// The storage decorator of ResidentAdmissionCapTests behaviour (i), over `FullFetchFaultRowStore`
// (ResidentAdmissionCapTests+FullFetchFaultRowStore.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

/// A `Storage` decorator whose `rowStore` is a `FullFetchFaultRowStore`.
///
/// Every other operation forwards to the wrapped storage. Transaction blocks
/// see the backing transaction's row store unfaulted: the build reads outside
/// any transaction.
///
/// `@unchecked Sendable`: holds the `@unchecked Sendable` row store of
/// ResidentAdmissionCapTests+FullFetchFaultRowStore.swift,
/// reached serially through the VectorStore actor.
final class FullFetchFaultStorage: Storage, @unchecked Sendable {

    private let backing: any Storage
    private let faultRowStore: FullFetchFaultRowStore

    init(backing: any Storage) {
        self.backing = backing
        self.faultRowStore = FullFetchFaultRowStore(backing: backing.rowStore)
    }

    /// Fault the next full fetch of `vectors` with `mode`.
    func faultNextFullFetch(_ mode: FullFetchFaultRowStore.Mode) {
        faultRowStore.armed = mode
    }

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { faultRowStore }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { backing.observer }

    func open(schema: SchemaDeclaration) async throws {
        try await backing.open(schema: schema)
    }

    func close() async {
        await backing.close()
    }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await backing.transaction(isolation: isolation, block)
    }

    func currentSchemaVersion() async throws -> Int {
        try await backing.currentSchemaVersion()
    }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await backing.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await backing.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws {
        try await backing.migrate(to: schema)
    }
}
