// SensitivityOutboundTests+ScriptedStorage.swift
//
// The storage SensitivityOutboundTests wraps: it observes through a ScriptedObserver.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    /// A storage that forwards to `inner` but observes through a
    /// `ScriptedObserver`, reads rows from `rows` when given, and faults reads
    /// through `fault` when given.
    struct ScriptedStorage: Storage {
        let inner: any Storage
        let rows: (any RowStore)?
        let scripted: ScriptedObserver
        let fault: ReadFault?

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore {
            let held = rows ?? inner.rowStore
            guard let fault else { return held }
            return FaultingRows(base: held, fault: fault)
        }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { scripted }

        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
        func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(isolation: IsolationLevel,
                                      _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            try await inner.transaction(isolation: isolation, block)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
        func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
        func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
    }
}
