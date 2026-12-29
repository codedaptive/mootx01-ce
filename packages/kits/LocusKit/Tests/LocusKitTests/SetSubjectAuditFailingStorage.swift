// SetSubjectAuditFailingStorage.swift: the failure-injection Storage wrapper family for the SubjectRepresentationTests atomicity test (refusing audit log, transaction view, storage), kept together as one wrapper family.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// `AuditLog` wrapper that refuses to append `"setSubject"` events and
/// delegates everything else, so gated-capture genesis events still seal.
private struct SetSubjectAppendRefusingAuditLog: AuditLog {
    let inner: any AuditLog

    struct InjectedAuditFailure: Error {}

    func append(_ event: AuditEvent) async throws {
        if event.verb == "setSubject" { throw InjectedAuditFailure() }
        try await inner.append(event)
    }
    func appendBatch(_ events: [AuditEvent]) async throws {
        try await inner.appendBatch(events)
    }
    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await inner.iterate(after: after, rowID: rowID, limit: limit)
    }
    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await inner.eventsForRow(rowID)
    }
    func count() async throws -> Int {
        try await inner.count()
    }
}

/// Transaction view handed to the block: same row/blob stores as the real
/// transaction, failing audit log.
private struct SetSubjectFailingTransaction: StorageTransaction {
    let inner: any StorageTransaction
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { SetSubjectAppendRefusingAuditLog(inner: inner.auditLog) }
}

/// Storage wrapper over a real backend whose `auditLog` (both direct and
/// transactional) refuses `"setSubject"` appends.
struct SetSubjectAuditFailingStorage: Storage {
    let inner: any Storage

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { SetSubjectAppendRefusingAuditLog(inner: inner.auditLog) }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws {
        try await inner.open(schema: schema)
    }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async {
        await inner.close()
    }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { txn in
            try await block(SetSubjectFailingTransaction(inner: txn))
        }
    }
    func currentSchemaVersion() async throws -> Int {
        try await inner.currentSchemaVersion()
    }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        try await inner.migrate(to: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
}
