// ReusedEstateAdoption.swift
//
// PersistenceKit opens the estate without conversion, refusing older layouts
// with `run mootx01 upgrade`. Reuse then resets moot-mgr history and activates
// the estate. The Rust twin is `adopt_reused_estate`.

import Foundation
import GeniusLocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite

enum ReusedEstateAdoption {
    static func adopt(record: EstateRecord, catalog: inout EstateCatalog,
                      configurationDirectory: URL,
                      using move: DataRetention.Mover = DataRetention.systemTrash) async throws {
        try await upgrade(record: record)
        try DataRetention.applyReuse(configurationDirectory: configurationDirectory, using: move)
        try catalog.activate(name: record.name)
    }

    private static func upgrade(record: EstateRecord) async throws {
        let databaseURL = record.databaseURL
        let encryption: EstateEncryptionConfig
        do {
            switch EstateOpenPosture.fileState(at: databaseURL) {
            case .absent:
                return
            case .empty:
                try EstateEncryptionMigrator.checkPreEncryptionOrphan(at: databaseURL)
                return
            case .plaintext, .ciphertext:
                encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: record).encryption
            }
        } catch {
            throw inspectFailure(databaseURL, error)
        }

        let storage: SQLiteStorage
        do {
            storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: databaseURL, busyTimeout: 5.0),
                encryptionConfig: encryption
            ))
        } catch StorageError.sqliteInitializeFailed(let rc) {
            // The process-wide initialisation refusal keeps its own text
            // (ESTATEENCRYPTION_SPEC § 7), as in the Rust twin.
            throw StorageError.sqliteInitializeFailed(rc: rc)
        } catch {
            throw inspectFailure(databaseURL, error)
        }
        do {
            try await storage.open(schema: SchemaDeclaration(kitID: "mootx01.install-reuse", version: 0, tables: []))
        } catch {
            await storage.close()
            throw Failure(message: "cannot upgrade reused estate \(databaseURL.path): \(error)")
        }
        await storage.close()
    }

    private static func inspectFailure(_ databaseURL: URL, _ error: any Error) -> Failure {
        Failure(message: "cannot inspect reused estate \(databaseURL.path): \(error)")
    }

    private struct Failure: Error, CustomStringConvertible {
        let message: String
        var description: String { message }
    }
}
