// Estate+CountTombstonedNodeRows.swift
//
// Estate pass-through for the `nodes` table tombstoned row count kept by `DrawerStore`.

extension Estate {

    /// Count the tombstoned rows (`lifecycle` 1) in the `nodes` table via a SQL
    /// `COUNT(*)`, bypassing row-decode. Delegates to
    /// `DrawerStore.countTombstonedNodeRows`.
    public func countTombstonedNodeRows() async throws -> Int {
        try await store.countTombstonedNodeRows()
    }
}
