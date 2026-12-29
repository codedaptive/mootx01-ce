// CallRecordingStorage.swift
// The forwarding Storage that logs every call before it forwards it, for EstateFormatRequireCurrentTests.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import GeniusLocusKitTestSupport

/// A forwarding `Storage` that logs every call on every surface, then forwards
/// it unchanged. The log is written before the forward, so an error that the
/// caller swallows is still in the log.
final class CallRecordingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    let log = StorageCallLog()

    init(wrapping inner: any Storage) {
        self.inner = inner
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }

    var rowStore: any RowStore {
        CallRecordingRowStore(inner: inner.rowStore, log: log)
    }

    var blobStore: any BlobStore {
        log.record("blobStore", permitted: false)
        return inner.blobStore
    }

    var auditLog: any AuditLog {
        log.record("auditLog", permitted: false)
        return inner.auditLog
    }

    var observer: any StorageObserver {
        log.record("observer", permitted: false)
        return inner.observer
    }

    var datasetStore: any DatasetStore {
        get throws {
            log.record("datasetStore", permitted: false)
            return try inner.datasetStore
        }
    }

    func open(schema: SchemaDeclaration) async throws {
        log.record("open(schema: \(schema.kitID))", permitted: false)
        try await inner.open(schema: schema)
    }

    func openExisting(schema: SchemaDeclaration) async throws {
        // Permitted: the stamp read registers the format declaration this way,
        // and `openExisting` makes no DDL and no persistent write (S-221 R3).
        log.record("openExisting(schema: \(schema.kitID))", permitted: true)
        try await inner.openExisting(schema: schema)
    }

    func tableExists(_ name: String) async throws -> Bool {
        log.record("tableExists(\(name))", permitted: true)
        return try await inner.tableExists(name)
    }

    func hasNoTables() async throws -> Bool {
        log.record("hasNoTables()", permitted: true)
        return try await inner.hasNoTables()
    }

    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        log.record("schemaLedgerVersion(for: \(kitID))", permitted: true)
        return try await inner.schemaLedgerVersion(for: kitID)
    }

    func close() async {
        log.record("close()", permitted: false)
        await inner.close()
    }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        log.record("transaction(isolation:)", permitted: false)
        return try await inner.transaction(isolation: isolation, block)
    }

    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        log.record("withBulkWrites", permitted: false)
        return try await inner.withBulkWrites(body)
    }

    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        log.record("withDeferredCheckpoints(walPages:)", permitted: false)
        return try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        log.record("captureInventorySnapshot(limits:)", permitted: false)
        return try await inner.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int {
        log.record("currentSchemaVersion()", permitted: true)
        return try await inner.currentSchemaVersion()
    }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        log.record("currentSchemaVersion(for: \(kitID))", permitted: true)
        return try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        log.record("renameSchemaKit(from: \(oldKitID), to: \(newKitID))", permitted: false)
        return try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws {
        log.record("migrate(to: \(schema.kitID))", permitted: false)
        try await inner.migrate(to: schema)
    }
}
