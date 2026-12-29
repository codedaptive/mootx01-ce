// SynapseKitTestSupport+TapStorage.swift
//
// Shadow mutation transaction: the tapped storage and a value-type storage.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

/// Plain storage whose row stores, the storage-level one and each
/// transaction block's, go through one tap. A transaction that wrote rows
/// can be failed after its block returns (PK rolls it back) or followed by a
/// hook once it has committed. An opt-in hold, chosen before subscription,
/// delays vector receipts to test late delivery without changing other cases.
final class TapStorage: Storage, Sendable {
    private struct Arming: Sendable {
        var afterCommit: (@Sendable () async -> Void)?
        var commitFailure: InjectedCommitFailure?
        var rows: (any RowStore)?
    }

    let backing: any Storage
    let tap = RowTap()
    private let receiptHold: Hold?
    private let arming = Mutex(Arming())

    init(backing: any Storage, receiptHold: Hold? = nil) {
        self.backing = backing
        self.receiptHold = receiptHold
    }

    /// The open transaction block's own (tapped) rows, under any wrapper.
    var transactionRows: (any RowStore)? { arming.withLock { $0.rows } }

    func afterNextWritingCommit(_ hook: @escaping @Sendable () async -> Void) {
        arming.withLock { $0.afterCommit = hook }
    }

    func failNextWritingCommit() {
        arming.withLock { $0.commitFailure = InjectedCommitFailure() }
    }

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { TappedRows(backing: backing.rowStore, tap: tap) }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver {
        guard let receiptHold else { return backing.observer }
        return HeldObserver(backing: backing.observer, hold: receiptHold)
    }

    func open(schema: SchemaDeclaration) async throws { try await backing.open(schema: schema) }
    func close() async { await backing.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let wrote = Cell(false)
        let value = try await backing.transaction(isolation: isolation) { [self] txn in
            let rows = TappedRows(backing: txn.rowStore, tap: tap)
            let writesBefore = tap.writes()
            arming.withLock { $0.rows = rows }
            defer { arming.withLock { $0.rows = nil } }
            let result = try await block(DecoratedTransaction(rowStore: rows, base: txn))
            guard tap.writes() > writesBefore else { return result }
            wrote.value = true
            if let failure = arming.withLock({ s -> InjectedCommitFailure? in
                defer { s.commitFailure = nil }
                return s.commitFailure
            }) {
                throw failure
            }
            return result
        }
        if wrote.value, let hook = arming.withLock({ s -> (@Sendable () async -> Void)? in
            defer { s.afterCommit = nil }
            return s.afterCommit
        }) {
            await hook()
        }
        return value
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

/// A value-type Storage: it has no reference identity, so no controller.
struct ValueStorage: Storage {
    let backing: any Storage

    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { backing.rowStore }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { backing.observer }

    func open(schema: SchemaDeclaration) async throws { try await backing.open(schema: schema) }
    func close() async { await backing.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await backing.transaction(isolation: isolation, block)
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
