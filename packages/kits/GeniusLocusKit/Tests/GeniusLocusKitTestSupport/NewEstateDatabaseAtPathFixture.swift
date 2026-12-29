// NewEstateDatabaseAtPathFixture.swift (GeniusLocusKitTestSupport)
//
// The classifier's token for a SQLite fixture that creates an estate. The
// fixture takes the token from the path before any storage is built there:
// building a SQLite storage writes page 1, and the classifier never reads a
// built SQLite storage as new (S-195, S-234). It lives in
// GeniusLocusKitTestSupport so any test target that takes a SQLite path can share it.

import Foundation
import GeniusLocusKit

/// The path a fixture expected to hold no database already held one.
struct NotANewSQLitePath: Error {
    let url: URL
}

/// The token for the SQLite database at `url`, read before any storage is
/// built there. Throws when the path already holds a database: a fixture that
/// takes it after building the storage is a fixture bug.
public func newEstateDatabase(at url: URL) throws -> NewEstateDatabase {
    guard let token = try EstateDatabaseClassifier.sqliteFile(at: url) else { throw NotANewSQLitePath(url: url) }
    return token
}
