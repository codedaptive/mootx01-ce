// ContainerVectorWriteTests+GenerationChangeStorage.swift
//
// The storage of ContainerVectorWriteTests (ContainerVectorWriteTests.swift) that changes the serving
// generation once, through `GenerationChangeRows`
// (ContainerVectorWriteTests+GenerationChangeRows.swift).

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
import Synchronization
import Testing
@testable import SynapseKit

// Change the registry on the upsert's own row store to exercise the final
// generation check before the transaction can commit.
final class GenerationChangeStorage: Storage, Sendable {
    private struct State: Sendable {
        var modelID: String?
        var generation: Int64 = 0
        var fired = false
    }
    private let state = Mutex(State())
    let backing: any Storage

    init(backing: any Storage) { self.backing = backing }

    func arm(modelID: String, generation: Int64) {
        state.withLock { $0.modelID = modelID; $0.generation = generation; $0.fired = false }
    }
    var fired: Bool { state.withLock { $0.fired } }

    func takeGeneration(table: String, values: [String: TypedValue]) -> Int64? {
        guard table == "vectors", case .text(let modelID)? = values["model_id"] else { return nil }
        return state.withLock { state in
            guard state.modelID == modelID else { return nil }
            state.modelID = nil
            return state.generation
        }
    }
    func markFired() { state.withLock { $0.fired = true } }

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { GenerationChangeRows(backing: backing.rowStore, owner: self) }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { backing.observer }
    func open(schema: SchemaDeclaration) async throws { try await backing.open(schema: schema) }
    func close() async { await backing.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await backing.transaction(isolation: isolation) { [self] txn in
            try await block(DecoratedTransaction(rowStore: GenerationChangeRows(backing: txn.rowStore, owner: self), base: txn))
        }
    }
    func currentSchemaVersion() async throws -> Int { try await backing.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await backing.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await backing.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await backing.migrate(to: schema) }
}
