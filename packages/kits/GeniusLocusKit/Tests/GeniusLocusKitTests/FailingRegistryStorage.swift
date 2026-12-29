// FailingRegistryStorage.swift
// The estate storage EncoderLaneOffTests fails registry reads through;
// design notes in EncoderActivationTests.swift.

import PersistenceKit

/// An estate storage whose row store is a `FailingRegistryRowStore`.
final class FailingRegistryStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let failing: RegistryFailSwitch

    init(inner: any Storage, failing: RegistryFailSwitch) {
        self.inner = inner
        self.failing = failing
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { FailingRegistryRowStore(inner: inner.rowStore, failing: failing) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
