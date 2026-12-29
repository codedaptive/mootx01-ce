// SynapseKitIntegrationTestSupport+Rig.swift
//
// Shared resident recovery: the rig of storage, store and sidecar.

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

/// A SQLite estate behind the recovery decorators, and its shared VectorStore.
struct Rig: Sendable {
    let storage: RecoveryStorage
    let store: VectorStore
    let sidecarDirectory: URL?
    let sidecarURL: URL?
    let installed: InstallReceipts

    static func make(sidecar: Bool) async throws -> Rig {
        let database = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("synapsekit-recovery", "sqlite3"), busyTimeout: 5.0)))
        let storage = RecoveryStorage(backing: database)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        var directory: URL?
        var sidecarFile: URL?
        if sidecar {
            let dir = ScratchDirectory.active.appendingPathComponent("sidecar-\(UUID().uuidString)", isDirectory: true)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            directory = dir
            sidecarFile = dir.appendingPathComponent("recovery.vec")
        }
        let store = try VectorStore.shared(for: storage, sidecarURL: sidecarFile)
        let installed = InstallReceipts()
        await store._setResidentNotificationInstallProbe { installed.accept($0) }
        return Rig(storage: storage, store: store, sidecarDirectory: directory, sidecarURL: sidecarFile, installed: installed)
    }

    /// Read all `vectors` rows, keeping the last row per item ID, with all columns.
    /// Call only when each item has one row.
    func committedRows() async throws -> [String: [String: TypedValue]] {
        let rows = try await storage.rowStore.query(table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        var byItem: [String: [String: TypedValue]] = [:]
        for row in rows {
            guard case .text(let item)? = row.values["item_id"] else { continue }
            byItem[item] = row.values
        }
        return byItem
    }

    func breakSidecar() throws {
        guard let sidecarDirectory else { return }
        try FileManager.default.removeItem(at: sidecarDirectory)
    }

    func mendSidecar() throws {
        guard let sidecarDirectory else { return }
        try FileManager.default.createDirectory(at: sidecarDirectory, withIntermediateDirectories: true)
    }
}
