// EstateAdmin+NewDatabase.swift
//
// The GLK new-database token helpers `makeStorage` uses: each reads a source
// database before any store opens on it and returns its token, or refuses it.

import Foundation
import GeniusLocusKit
import PersistenceKit

extension EstateAdmin {
    /// GLK's token for the SQLite file at `url`, read before any storage opens on it,
    /// or the refusal. A path that already holds a database is refused untouched.
    /// The twin of Rust's `new_sqlite_database`.
    static func newSQLiteDatabase(at url: URL) throws -> NewEstateDatabase {
        let newDatabase: NewEstateDatabase?
        do {
            newDatabase = try EstateDatabaseClassifier.sqliteFile(at: url)
        } catch {
            throw SourceDatabaseRefusal(reason: "source database could not be classified: \(error)")
        }
        guard let newDatabase else {
            throw SourceDatabaseRefusal(reason: "source database is not new: \(url.path) already holds a database")
        }
        return newDatabase
    }

    /// GLK's token for an InMemory storage no store has opened on yet, or the refusal.
    /// The twin of Rust's `new_in_memory_database`.
    static func newInMemoryDatabase(_ storage: any Storage) async throws -> NewEstateDatabase {
        let state: EstateDatabaseState
        do {
            state = try await EstateDatabaseClassifier.classify(storage: storage)
        } catch {
            throw SourceDatabaseRefusal(reason: "source database could not be classified: \(error)")
        }
        guard case let .new(newDatabase) = state else {
            throw SourceDatabaseRefusal(reason: "source database is not new: \(state)")
        }
        return newDatabase
    }
}
