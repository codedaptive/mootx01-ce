// withOpenEstate.swift
//
// Open the selected estate for one operation and close it after.

import ArgumentParser
import Foundation
import ModelRuntimeKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite

// MARK: - Shared estate open

func withOpenEstate<T: Sendable>(
    db: String?,
    command: String = "preference",
    _ body: (GeniusLocusKit, EstateHandle) async throws -> T
) async throws -> T {
    let estate = try EstateOpen.catalog(selecting: db).active
    let isNewDatabase = !FileManager.default.fileExists(atPath: estate.databaseURL.path)
    let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: estate)
    do {
        if let declaration = resolved.declaration {
            _ = try EstateOpenPosture.requireRequestedPosture(
                declared: declaration, for: estate, custody: KeychainEstateKeyCustody())
        }
    } catch let mismatch as EstateOpenPosture.PostureMismatch {
        let text = RequestedPosture.refusalLine(command: command, mismatch) + "\n"
        Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
        throw ExitCode.failure
    }
    let encryption = resolved.encryption
    let configuration = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0),
        encryptionConfig: encryption
    )
    // The token is bound to the database path by its resolved parent
    // directory, so the directory exists before it is minted. A file that
    // appeared after the absence check mints no token and is refused, never
    // opened unstamped.
    let newDatabase: NewEstateDatabase?
    if isNewDatabase {
        try FileManager.default.createDirectory(
            at: estate.databaseURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        guard let minted = try EstateDatabaseClassifier.sqliteFile(at: estate.databaseURL) else {
            throw ServeCommand.FirstRunDatabaseNotNew(database: estate.databaseURL.path)
        }
        newDatabase = minted
    } else {
        newDatabase = nil
    }
    let storage = try SQLiteStorage(configuration: configuration)
    let kit = GeniusLocusKit()
    // One instant for this operation: the open, and on a new database its
    // layout stamp and manifest `created` date.
    let now = Date()
    let handle: EstateHandle
    do {
        handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
            identityKeyStore: estate.kind == .registered ? nil : InMemoryEstateIdentityKeyStore(),
            now: now
        )
    } catch {
        await storage.close()
        throw error
    }
    do {
        if let newDatabase {
            try await kit.provisionDefaultEncoderIfAbsent(for: handle)
            _ = try await GLKMigrationCatalog.createCurrentLayout(
                kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            if !FileManager.default.fileExists(atPath: estate.manifestURL.path) {
                let posture: EstateManifest.Encryption
                switch encryption.mode {
                case .plaintext: posture = .plaintext
                case .off: posture = .off
                case .rowEncryption, .fullDatabase: posture = .encrypted
                }
                let manifest = EstateManifest(
                    name: estate.name,
                    schemaVersion: GeniusLocusKitSchema.version,
                    formatVersion: .current,
                    encryption: posture,
                    created: ISO8601DateFormatter().string(from: now))
                try EstateCatalog.writeManifest(manifest, to: estate)
            }
            if estate.kind == .registered, encryption.mode == .plaintext || encryption.mode == .off {
                let text = (encryption.mode == .off ? UnencryptedCreation.off : .plaintext)
                    .notice(command: command, name: estate.name, directory: estate.directory) + "\n"
                Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
            }
        }
        let result = try await body(kit, handle)
        try await kit.close(handle)
        await storage.close()
        return result
    } catch {
        try? await kit.close(handle)
        await storage.close()
        throw error
    }
}
