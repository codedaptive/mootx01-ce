// ShadowSwapTests+FaultStorage.swift: the fault-injecting storage and the hook logs.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

/// Fault-injecting Storage decorator for the interrupted-flip test.
///
/// Wraps a real `SQLiteStorage` and replaces its `rowStore` with a
/// `FaultRowStore` so `VectorStore` exercises the fault path through its
/// normal `storage.rowStore` access pattern; a transaction block's row store
/// is the same fault over the transaction's own. All other Storage operations
/// delegate to the underlying backing storage, including `open` and `close`.
///
/// `@unchecked Sendable`: holds a reference-type `FaultRowStore` that is
/// itself `@unchecked Sendable`. Each test builds its own instance and reaches
/// it serially through the VectorStore actor (the test task awaits each call in
/// turn), so no access to the assembly is concurrent.
final class FaultStorage: Storage, @unchecked Sendable {

    private let backing: any Storage
    let faultRowStore: FaultRowStore

    init(backing: any Storage) {
        self.backing = backing
        self.faultRowStore = FaultRowStore(backing: backing.rowStore)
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

    /// The block's row store is the same fault over the transaction's own.
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let fault = faultRowStore
        return try await backing.transaction(isolation: isolation) { txn in
            try await block(DecoratedTransaction(rowStore: fault.over(txn.rowStore), base: txn))
        }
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

/// Values a test hook records from inside the store's own call chain.
actor GenerationLog {
    private(set) var values: [Int64] = []
    func append(_ value: Int64) { values.append(value) }
}

/// What a fault hook saw right after its cosine query: whether the model's
/// float index and its HNSW graph were resident, and the hits.
actor FlipQueryLog {
    private(set) var ran = false
    private(set) var floatResident = false
    private(set) var graphResident = false
    private(set) var hits: [VectorMatch] = []

    func record(floatResident: Bool, graphResident: Bool, hits: [VectorMatch]) {
        ran = true
        self.floatResident = floatResident
        self.graphResident = graphResident
        self.hits = hits
    }
}

/// Matches collected inside a fault hook.
actor MatchLog {
    private(set) var matches: [VectorMatch] = []
    func append(_ batch: [VectorMatch]) { matches.append(contentsOf: batch) }
}
