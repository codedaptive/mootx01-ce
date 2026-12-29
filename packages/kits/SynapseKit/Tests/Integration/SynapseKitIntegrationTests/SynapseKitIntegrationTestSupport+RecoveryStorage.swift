// SynapseKitIntegrationTestSupport+RecoveryStorage.swift
//
// Shared resident recovery: the storage decorator with an after-commit hook.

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

/// Wraps a real Storage. A one-shot hook runs after the next transaction commits,
/// so a test can act inside a publish, between its committed read and its install.
final class RecoveryStorage: Storage, @unchecked Sendable {
    private let backing: any Storage
    let scripted: ScriptedObserver
    private let hookLock = NSLock()
    private var afterCommit: (@Sendable () async throws -> Void)?
    private var transactionCompletions = 0

    /// Successful gated transactions, counted before the after-commit hook.
    var completedTransactions: Int {
        hookLock.withLock { transactionCompletions }
    }

    init(backing: any Storage) {
        self.backing = backing
        self.scripted = ScriptedObserver(backing: backing.observer)
    }

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { backing.rowStore }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { scripted }

    func armAfterNextTransaction(_ hook: @escaping @Sendable () async throws -> Void) {
        setHook(hook)
    }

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
        let result = try await backing.transaction(isolation: isolation, block)
        hookLock.withLock { transactionCompletions += 1 }
        if let hook = takeHook() {
            try await hook()
        }
        return result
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

    private func setHook(_ hook: (@Sendable () async throws -> Void)?) {
        hookLock.lock()
        defer { hookLock.unlock() }
        afterCommit = hook
    }

    private func takeHook() -> (@Sendable () async throws -> Void)? {
        hookLock.lock()
        defer { hookLock.unlock() }
        let hook = afterCommit
        afterCommit = nil
        return hook
    }
}
