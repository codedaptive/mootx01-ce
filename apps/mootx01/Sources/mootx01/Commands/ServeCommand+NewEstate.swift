// ServeCommand+NewEstate.swift
//
// ServeCommand's first-run steps: the new-estate test and the new-database token.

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
    /// Whether the estate's database file is new: `.absent` (which includes a directory at
    /// the path) or `.empty` (zero length), by the product's file-state classifier. A new
    /// estate has no format stamp and is created by the open; any other file is an existing
    /// estate, which a serve checks and does not prepare.
    ///
    /// Read it BEFORE `openSQLiteStorage`: the SQLite backend creates the file when it opens,
    /// so a test made after the open would call every new estate an existing one. The two steps
    /// are not atomic, so a first run reads the file again right before its raw open
    /// (`mintNewEstateDatabase`): a file a concurrent writer filled in between mints no token
    /// and the open is refused. A mount is classified right before its own raw open, in
    /// `ServeMounts.open`. The served estate is classified once, in `run`, and its token is
    /// minted right before its raw open.
    ///
    /// - Parameter estate: The estate to open.
    /// - Returns: True for a new estate (first run).
    static func isNewEstate(_ estate: EstateRecord) -> Bool {
        switch EstateOpenPosture.fileState(at: estate.databaseURL) {
        case .absent, .empty:
            return true
        case .plaintext, .ciphertext:
            return false
        }
    }

    /// The new-database token of a first run's SQLite estate, read right before its raw open.
    ///
    /// GeniusLocusKit's classifier reads the database path before any storage opens on it
    /// (`EstateDatabaseClassifier.sqliteFile(at:)`) and binds the token to that path, so it is
    /// minted from the URL the storage then opens. The database's parent directory is created
    /// first when it is absent: the token names the database by its resolved parent, and the
    /// storage open would create the same directory next.
    ///
    /// - Parameter estate: The estate a first run is about to open.
    /// - Returns: The token `openAndWire` hands to the catalog's `createCurrentLayout`.
    /// - Throws: `FirstRunDatabaseNotNew` when the file is no longer empty (it was filled after
    ///   `isNewEstate` read it); the classifier's own error for a path it refuses (a
    ///   directory, a symbolic link, a parent that does not resolve); the directory creation's
    ///   error.
    static func mintNewEstateDatabase(for estate: EstateRecord) throws -> NewEstateDatabase {
        try FileManager.default.createDirectory(
            at: estate.databaseURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        guard let newDatabase = try EstateDatabaseClassifier.sqliteFile(at: estate.databaseURL) else {
            throw FirstRunDatabaseNotNew(database: estate.databaseURL.path)
        }
        return newDatabase
    }
}

#endif
