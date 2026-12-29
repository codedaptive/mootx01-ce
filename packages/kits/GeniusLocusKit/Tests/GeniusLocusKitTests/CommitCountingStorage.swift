// CommitCountingStorage.swift
// A forwarding Storage that counts the commits made through it, for P05ArcticCentroidTests.

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import QueueKit
import SubstrateTypes
@testable import SynapseKit
import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// Counts the commits made through a storage: each `transaction` block, and
/// each write issued through the storage's own row store (an autocommit; a
/// block's writes go through the block's own handle and are not counted). On
/// SQLite each of these is one commit and one WAL autocheckpoint check.
final class CommitCountingStorage: Storage, @unchecked Sendable {
    final class Counter: @unchecked Sendable {
        private let lock = NSLock()
        private var commits = 0
        var count: Int { lock.withLock { commits } }
        func write() { lock.withLock { commits += 1 } }
        func block() { lock.withLock { commits += 1 } }
    }
    let inner: any Storage
    let counter = Counter()
    init(_ inner: any Storage) { self.inner = inner }
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { CommitCountingRows(base: inner.rowStore, counter: counter) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        let value = try await inner.transaction(isolation: isolation, block)
        counter.block()
        return value
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func schemaLadderBase() -> SchemaLadderBase? { inner.schemaLadderBase() }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
