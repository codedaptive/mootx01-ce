// ServeCommand+RequireCurrentEstateFormat.swift
//
// ServeCommand.requireCurrentEstateFormat: the format-stamp check of an existing estate.

#if os(macOS)
import Foundation
import Security
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import AriaResident
import FactExtractionKit
import FactExtractionKitProviders
import MootFactExtractorActivation
import Darwin

extension ServeCommand {
    /// Require the existing estate behind `storage` to carry the current format stamp.
    ///
    /// Reads the stamp through `EstateFormatStore.requireCurrent`, which creates nothing and
    /// writes nothing. Callers run it only for an existing estate (`isNewEstate` false),
    /// right after the storage opens and before the estate is created, opened or prepared.
    ///
    /// - Parameters:
    ///   - storage: The opened storage of the existing estate.
    ///   - estate: The estate, named in the refusal.
    /// - Throws: `EstateFormatRefusal` for a missing, older or newer stamp, or a stamp read that fails.
    static func requireCurrentEstateFormat(
        storage: any Storage,
        estate: EstateRecord
    ) async throws {
        do {
            try await EstateFormatStore(storage: storage).requireCurrent()
        } catch let error as EstateFormatError {
            throw EstateFormatRefusal(databasePath: estate.databaseURL.path, error: error)
        } catch {
            // `requireCurrent` only throws `EstateFormatError`; any other failure still
            // refuses the open, as a failed stamp read.
            throw EstateFormatRefusal(
                databasePath: estate.databaseURL.path,
                error: .storage(reason: String(describing: error)))
        }
    }
}

#endif
