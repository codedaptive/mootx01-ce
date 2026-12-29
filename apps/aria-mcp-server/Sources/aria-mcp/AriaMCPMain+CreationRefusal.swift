extension AriaMCPMain {
    /// The refusal of a database with no PersistenceKit schema ledger (S-195's
    /// `notAnEstate`): a PostgreSQL or in-memory database that holds tables, or
    /// an existing SQLite file with no ledger and no `_storagekit_audit` table
    /// (one with that table is a pre-ledger estate, `PreLedgerRefusal`).
    /// Creating an estate over it would write into someone else's data
    /// (S-234 R-1), so `run()` exits 1 instead.
    enum CreationRefusal: Error, Equatable, CustomStringConvertible {
        case notAnEstate

        var description: String {
            "the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it"
        }
    }
}
