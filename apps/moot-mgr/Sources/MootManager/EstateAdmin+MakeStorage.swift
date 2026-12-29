// EstateAdmin+MakeStorage.swift
//
// EstateAdmin's backing-storage construction for a new estate, with GLK's new-database token.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    /// Construct the backing `Storage` for the requested backend and mint GLK's
    /// new-database token for it (SQLite: before the storage is built). Internal so tests can build storage
    /// without opening an estate; the twin of Rust's `make_storage`
    /// in `rust/src/estate_admin/make_storage.rs`, which also takes the provision `now_secs` to stamp
    /// the manifest (here `provision(_:now:)` passes `now` to GLK, which stamps it).
    ///
    /// - InMemory: a volatile store; nothing touches the filesystem, the posture
    ///   source, or the key. `newInMemoryDatabase(_:)` classifies the storage before
    ///   any store has opened on it and mints the token.
    ///
    /// - Parameter estateID: The new estate's id; it names the SQLite file.
    /// - Returns: The token and the storage it was minted for.
    /// - Throws: `SourceDatabaseRefusal` when the database is not new or cannot be
    ///   classified; the key step's `AdminError`; a `StorageError` from building the storage.
    func makeStorage(
        backend: EstateBackendKind,
        estateID: UUID = UUID()
    ) async throws -> (newDatabase: NewEstateDatabase, storage: any Storage) {
        switch backend {
        case .inMemory:
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: estateID,
                backend: .inMemory,
                cacheConfig: cacheConfig
            ))
            return (try await Self.newInMemoryDatabase(storage), storage)
        case .sqlite:
            let posture = postureSource.resolve()
            let encryptionConfig: EstateEncryptionConfig
            switch (posture, try custody.keyForNewEstate(posture: posture)) {
            case (.encrypted, let key?):
                encryptionConfig = .fullDatabase(key: key)
            case (.encrypted, nil):
                throw AdminError.estateKeyUnavailable(detail: "the key step returned no key")
            case (.plaintext, _), (.off, _):
                encryptionConfig = .off
            }
            try FileManager.default.createDirectory(
                at: estatesDirectory,
                withIntermediateDirectories: true,
                attributes: nil
            )
            let url = estatesDirectory.appendingPathComponent("\(estateID.uuidString).sqlite", isDirectory: false)
            let newDatabase = try Self.newSQLiteDatabase(at: url)
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: estateID,
                backend: .sqlite(url: url),
                encryptionConfig: encryptionConfig,
                cacheConfig: cacheConfig
            ))
            return (newDatabase, storage)
        }
    }
}
