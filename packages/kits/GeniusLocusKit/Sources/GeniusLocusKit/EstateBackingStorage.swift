import PersistenceKit

/// A distinct backing store for `provision`'s Corpus and VectorStore, with
/// the proof that its database is new when it is.
public struct EstateBackingStorage: Sendable {
    public let storage: any Storage
    /// The token for `storage`'s database, or nil for a backing that already
    /// holds a current estate or is a new PostgreSQL or InMemory database. A
    /// distinct backing with no token is read with
    /// `EstateDatabaseClassifier.classify(storage:)` and admitted if it is new
    /// (only PostgreSQL or InMemory can be) or stamped current.
    public let newDatabase: NewEstateDatabase?

    public init(storage: any Storage, newDatabase: NewEstateDatabase?) {
        self.storage = storage
        self.newDatabase = newDatabase
    }
}
