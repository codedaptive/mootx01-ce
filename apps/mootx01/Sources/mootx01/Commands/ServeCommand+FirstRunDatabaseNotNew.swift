// ServeCommand+FirstRunDatabaseNotNew.swift
//
// ServeCommand.FirstRunDatabaseNotNew: the refusal of a first run whose database was filled after the new-estate test.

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
    /// Refusal of a first run whose database was not empty when its new-database token was
    /// read: it was filled after the new-estate test, so it is never created over. `serve`,
    /// its mounts and `withOpenEstate` (preference, facts) throw it.
    struct FirstRunDatabaseNotNew: Error, Sendable, Equatable, CustomStringConvertible {
        /// The database path, or `in memory` for an in-memory serve.
        let database: String

        var description: String {
            "cannot create estate at \(database.debugDescription): the database is no longer empty; nothing was created"
        }
    }
}

#endif
