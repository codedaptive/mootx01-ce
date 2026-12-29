// Trait+FreshPostgreSQLDatabase.swift

import Testing

extension Trait where Self == FreshPostgreSQLDatabaseTrait {
    /// A database of its own for each case of a live PostgreSQL test.
    public static var freshPostgreSQLDatabase: Self { Self() }
}
