import Foundation

extension Estate {

    /// Count all rows in the recall_trace table. Delegates to
    /// `DrawerStore.countRecallTraces`. Used by estate-status reporting.
    public func countRecallTraces() async throws -> Int {
        try await store.countRecallTraces()
    }

    /// Count all rows in the `drawers` table via a SQL `COUNT(*)` — bypasses
    /// row-decode entirely, so corrupt rows are counted. Used by the vault-export
    /// fail-loud path to distinguish "estate is genuinely empty" from "all rows
    /// are corrupt". Delegates to `DrawerStore.countDrawerRows`.
    public func countDrawerRows() async throws -> Int {
        try await store.countDrawerRows()
    }

    /// The drawer counts an estate status reports, by COUNT; no drawer row is
    /// read. Delegates to `DrawerStore.countStatusDrawers`.
    public func countStatusDrawers() async throws -> DrawerStatusCounts {
        try await store.countStatusDrawers()
    }

    /// The kg-fact counts an estate status reports. Delegates
    /// to `DrawerStore.countStatusKGFacts`.
    public func countStatusKGFacts() async throws -> KGFactStatusCounts {
        try await store.countStatusKGFacts()
    }

    /// Count all rows in the `tunnels` table via a SQL `COUNT(*)`, bypassing
    /// row-decode. Delegates to `DrawerStore.countTunnelRows`.
    public func countTunnelRows() async throws -> Int {
        try await store.countTunnelRows()
    }

    /// The tunnel counts by state over every tunnel row, tombstoned rows
    /// included. Delegates to `DrawerStore.countTunnelStates`.
    public func countTunnelStates() async throws -> TunnelStateCounts {
        try await store.countTunnelStates()
    }

    /// Count all rows in the `kg_facts` table via a SQL `COUNT(*)`, bypassing
    /// row-decode. Delegates to `DrawerStore.countKGFactRows`.
    public func countKGFactRows() async throws -> Int {
        try await store.countKGFactRows()
    }
}
