// NewEstateDatabase.swift
//
// The proof that an estate database is new (classification:
// EstateDatabaseClassifier.swift).
//
// The proof is `NewEstateDatabase`, which only this module mints. It carries
// the identity of the database it was read from (`EstateDatabaseIdentity`).
// Every creation entry (`GLKMigrationCatalog.createCurrentLayout`,
// `GeniusLocusKit.provision`) takes one and refuses a token whose identity is
// not its estate storage's; without a token an unstamped database is
// `migrationRequired` and nothing is written.

import Foundation
import PersistenceKit

/// Proof that a database read as S-195's new state before any store opened on
/// it, bound to that database's identity. The initializer is internal, so only
/// GeniusLocusKit mints one: a caller gets it from `EstateDatabaseClassifier`,
/// and nowhere else. Two tokens are equal only when their databases are.
public struct NewEstateDatabase: Sendable, Equatable, Hashable {
    let identity: EstateDatabaseIdentity

    init(identity: EstateDatabaseIdentity) {
        self.identity = identity
    }

    /// Whether this token was minted for the database `storage` is configured
    /// for. Throws `EstateFormatError.storage` when the storage's identity
    /// cannot be computed (a SQLite parent directory that does not resolve).
    package func isFor(_ storage: any Storage) throws -> Bool {
        try EstateDatabaseIdentity(of: storage) == identity
    }
}
