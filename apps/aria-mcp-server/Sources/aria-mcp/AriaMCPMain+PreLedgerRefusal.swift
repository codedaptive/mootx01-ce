extension AriaMCPMain {
    /// The refusal of a pre-ledger estate (S-714): an existing SQLite file with
    /// no PersistenceKit schema ledger that holds the `_storagekit_audit` base
    /// table. It is an estate from before the ledger, so only
    /// `mootx01 upgrade` may convert it. `run()` prints the description as the
    /// whole stderr line, with no `ARIA_MCP fatal:` prefix, the line S-714
    /// sets for both ports, and exits 1.
    struct PreLedgerRefusal: Error, Equatable, CustomStringConvertible {
        let path: String

        var description: String {
            "aria-mcp: cannot open SQLite estate at \"\(path)\": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped"
        }
    }
}
