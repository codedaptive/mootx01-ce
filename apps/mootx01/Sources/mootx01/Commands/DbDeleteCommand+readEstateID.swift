// DbDeleteCommand+readEstateID.swift
//
// Reads an estate's UUID for `db delete` on macOS, without contacting the
// identity-key store.

import Foundation
import GeniusLocusKit
import MootInstallerCore
#if os(macOS)
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
#endif

#if os(macOS)
extension DbDeleteCommand {
    static func readEstateID(
        of record: EstateRecord,
        identityKeyStore: any EstateIdentityKeyStore,
        now: Date
    ) async throws -> UUID {
        let encryption: EstateEncryptionConfig
        switch EstateOpenPosture.fileState(at: record.databaseURL) {
        case .absent, .empty:
            throw DbFailure("estate database at '\(record.databaseURL.path)' is missing or empty")
        case .ciphertext, .plaintext:
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: record).encryption
        }

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: encryption
        ))
        let kit = GeniusLocusKit()
        do {
            let handle = try await kit.open(
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
                identityKeyStore: identityKeyStore,
                federate: false,
                now: now
            )
            let estateID = handle.estateUUID
            try await kit.close(handle)
            await storage.close()
            return estateID
        } catch {
            await storage.close()
            throw error
        }
    }
}
#endif
