import GeniusLocusKit

extension AriaMCPMain {
    /// What `run()` does after the estate opens, decided from S-195's state of
    /// the database read before any store opened on it.
    enum FormatStep: Equatable {
        /// An existing SQLite estate, already stamp-checked, or a frozen serve:
        /// nothing.
        case none
        /// A new database: `GLKMigrationCatalog.createCurrentLayout` with this
        /// token, minted from the same path or storage the estate opens on.
        case create(NewEstateDatabase)
        case prepare
    }
}
