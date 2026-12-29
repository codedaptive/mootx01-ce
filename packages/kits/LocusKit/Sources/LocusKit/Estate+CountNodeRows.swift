// Estate+CountNodeRows.swift
//
// Estate pass-through for the `nodes` table total row count kept by `DrawerStore`.

extension Estate {

    /// Count all rows in the `nodes` table, tombstoned included, via a SQL
    /// `COUNT(*)`, bypassing row-decode. Delegates to `DrawerStore.countNodeRows`.
    public func countNodeRows() async throws -> Int {
        try await store.countNodeRows()
    }
}
