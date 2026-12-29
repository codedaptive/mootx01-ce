import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL

extension AriaMCPMain {
    /// The storage for a catalog record whose backend is PostgreSQL: the
    /// exact construction `run()` performs for that arm, kept separate so that
    /// `PostgreSQLEstateReopenTests` opens a live database through the path
    /// the shipped binary runs.
    ///
    /// The `estateID` minted here is not the estate's identity. On PostgreSQL
    /// one database is one estate: the backend keeps every
    /// estate's tables in the fixed schema `PostgreSQLStorage.estateSchemaName`
    /// and never reads `EstateConfiguration.estateID`, so every open of the
    /// same connection string reaches the same estate whatever ID it carries.
    /// The estate's identity is the manifest's `estate_uuid` row, read back as
    /// `EstateHandle.estateUUID` and stable across opens. PersistenceKit
    /// never reads the ID on this backend. Its readers are in GeniusLocusKit:
    /// it becomes the store ID of the transient in-memory signal and dreaming
    /// queues a PostgreSQL estate gets (queue-sibling derivation is SQLite-only),
    /// and the fallback audit ID of `EstatePreferenceTable`, which this path
    /// does not take because it passes the manifest UUID.
    ///
    /// The pool is lazy: no TCP connection opens here. Pool size, connection
    /// timeout and idle timeout are the defaults of PersistenceKit's
    /// `BackendConfiguration.postgresql` case (10, 5 s, 300 s).
    static func postgreSQLStorage(connectionString: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: connectionString)))
    }
}
