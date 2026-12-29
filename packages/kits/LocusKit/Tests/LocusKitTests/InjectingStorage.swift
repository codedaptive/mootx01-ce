// InjectingStorage.swift
// The fault-injecting Storage wrapper FoldInParityTests uses for its vault-floor and coverage tests.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// Wraps `base` for the vault-floor and coverage tests, and is armed after a fixture is built.
/// It raises a mark through the base just before the next `.serializable` bracket opens (the
/// source transaction both writers open), and it fails every `.readCommitted` bracket (the
/// isolation container coverage opens; no source write uses it). Everything else forwards.
final class InjectingStorage: Storage, @unchecked Sendable {
    let base: any Storage
    private let lock = NSLock()
    private var pendingRaise: (@Sendable (any RowStore) async throws -> Void)?
    private var failingCoverage = false

    init(base: any Storage) { self.base = base }

    /// Runs `action` against the base's rows once, before the next `.serializable` bracket opens.
    func raiseBeforeSourceTransaction(_ action: @escaping @Sendable (any RowStore) async throws -> Void) {
        lock.lock(); defer { lock.unlock() }
        pendingRaise = action
    }

    /// Makes every `.readCommitted` bracket throw `InjectedCoverageFault` until set back to false.
    func setCoverageFailure(_ on: Bool) {
        lock.lock(); defer { lock.unlock() }
        failingCoverage = on
    }

    private func takeRaise() -> (@Sendable (any RowStore) async throws -> Void)? {
        lock.lock(); defer { lock.unlock() }
        let action = pendingRaise
        pendingRaise = nil
        return action
    }

    private var coverageFails: Bool {
        lock.lock(); defer { lock.unlock() }
        return failingCoverage
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        if case .readCommitted = isolation, coverageFails { throw InjectedCoverageFault() }
        if case .serializable = isolation, let action = takeRaise() { try await action(base.rowStore) }
        return try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
}
