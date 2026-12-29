// IndexDeclaration.swift
//
// One index of a schema declaration.

import Foundation

public struct IndexDeclaration: Sendable {
    public let name: String
    public let table: String
    public let columns: [String]
    public let unique: Bool
    /// Partial index: when set, only rows matching this predicate are
    /// indexed (`CREATE INDEX ... WHERE <predicate>`). A query uses the index
    /// only when its WHERE clause contains these same terms, so a kit
    /// declares the predicate value its query is built from rather than a
    /// copy. SQLite matches bound parameters against the index terms at
    /// prepare time, so a query may keep binding its values; it then
    /// re-checks each bound term against the table row. A query that must
    /// read the index alone wraps the predicate in `.literal`. `nil` indexes
    /// every row. The InMemory backend indexes each declared column for
    /// equality lookups over every row, whatever this predicate, and enforces
    /// no uniqueness.
    public let predicate: StoragePredicate?
    /// The collation of the index's text keys; `nil` keeps each backend's
    /// default. On PostgreSQL each key column the table declares `.text`
    /// (in `columns` or `generatedColumns`) is created `COLLATE "C"`; other
    /// key columns are unchanged, an index on a table the schema does not
    /// declare gets no `COLLATE`, and the partial `WHERE` is not collated.
    /// SQLite ignores it (its default `BINARY` collation is byte order
    /// already); InMemory ignores it. It enters the layout signature.
    /// `CREATE INDEX IF NOT EXISTS` leaves an existing same-named index as it
    /// is, so collating an existing index needs a new name, or `dropIndex`
    /// then `addIndex`.
    public let collation: IndexCollation?

    public init(name: String, table: String, columns: [String], unique: Bool = false,
                predicate: StoragePredicate? = nil, collation: IndexCollation? = nil) {
        self.name = name
        self.table = table
        self.columns = columns
        self.unique = unique
        self.predicate = predicate
        self.collation = collation
    }

    /// The `WHERE` body of a partial index with every value written as a
    /// literal (index DDL cannot bind parameters), or nil for a full index.
    /// The one rendering SQLite DDL, PostgreSQL DDL and the layout signature
    /// share; both SQL dialects accept it.
    ///
    /// - Throws: `StorageError.invalidIdentifier` for a column name outside
    ///   `[A-Za-z_][A-Za-z0-9_]*`; `StorageError.invalidQuery` for a
    ///   predicate case or value an index predicate cannot hold (`in`,
    ///   `like`, `not`, a value that is not an integer or text).
    public func predicateSQL() throws -> String? {
        try predicate?.literalSQL()
    }
}
