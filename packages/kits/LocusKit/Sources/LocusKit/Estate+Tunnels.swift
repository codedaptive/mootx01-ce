import Foundation

extension Estate {

    // MARK: - Association graph

    /// Every non-tombstoned tunnel whose source is `wing`, in stable
    /// filed-at order. The estate-level public read over the association
    /// graph (`DrawerStore.tunnelsFrom(wing:)`) — the edge set the
    /// structural reasoning lenses build their drawer graph from. A wing
    /// with no outgoing tunnels reads empty rather than throwing.
    ///
    /// Sensitivity gate: the store query filters only by source wing +
    /// tombstone, so it would return restricted/secret tunnel edges
    /// (endpoint ids, free-form labels, adjective bitmaps) that the drawer
    /// recall pipeline excludes by default. Apply the same no-claims
    /// sensitivity ceiling BitmapEvaluator inserts for drawers — Normal
    /// tier (normal + elevated) visible, restricted/secret excluded — so a
    /// reasoning lens reading the graph never sees an edge above the
    /// default recall ceiling. Synthetic containment edges carry
    /// adjectiveBitmap 0 (Normal) and always pass. The gate is enforced here,
    /// at the source, so every caller is covered.
    ///
    /// `includingRestricted` is the ONE sanctioned widening: the vault
    /// export's `.believedIncludingPrivate` scope — the owner's explicit
    /// opt-in for Private-tier bulk export — must carry
    /// provenance tunnels to restricted drawers, mirroring the drawer-side
    /// tier rule (`VaultExportScope.includesPrivateTier`). Secret-tier edges
    /// are excluded UNCONDITIONALLY — no parameter widens past restricted,
    /// matching the drawer side where secret never bulk-exports.
    public func tunnelsFromWing(
        _ wing: String,
        includingRestricted: Bool = false
    ) async throws -> [Tunnel] {
        try await store.tunnelsFrom(wing: wing)
            .filter {
                switch $0.adjectiveSensitivity {
                case .normal, .elevated: return true
                case .restricted: return includingRestricted
                case .secret: return false
                }
            }
    }

    /// All non-tombstoned tunnels across all wings, in filed-at order.
    /// Used by the dreaming daemon to suppress candidate proposals that
    /// already have a Tunnel. Delegates to `DrawerStore.allTunnels`.
    public func allTunnels() async throws -> [Tunnel] {
        try await store.allTunnels()
    }

    /// All confirmed-active, non-retired tunnels across all wings.
    ///
    /// Active-edge view: only tunnels with `lifecycle == .active` (bits 3–5 = 0)
    /// and `isRetired == false` (bit 13 clear) are returned. Proposed, withdrawn,
    /// and superseded tunnels are excluded; full history is reachable via
    /// `allTunnels()`. Delegates to `DrawerStore.allActiveTunnels`.
    public func allActiveTunnels() async throws -> [Tunnel] {
        try await store.allActiveTunnels()
    }

    /// Active non-tombstoned tunnels whose `sourceDrawerId` equals `drawerId`.
    ///
    /// Pushes source-drawer equality, tombstone guard, and lifecycle/retirement
    /// bitmap predicates into SQL so that SQLite evaluates them before any row
    /// is allocated in Swift. Delegates to `DrawerStore.activeTunnelsFrom`.
    public func activeTunnelsFrom(drawerId: String) async throws -> [Tunnel] {
        try await store.activeTunnelsFrom(drawerId: drawerId)
    }

    /// Active non-tombstoned tunnels from every source in `drawerIds`,
    /// grouped by source, each group in `filedAt` order; one query per chunk
    /// of sources rather than one per source. Delegates to
    /// `DrawerStore.activeTunnelsFrom(drawerIds:)`.
    public func activeTunnelsFrom(drawerIds: [String]) async throws -> [String: [Tunnel]] {
        try await store.activeTunnelsFrom(drawerIds: drawerIds)
    }

    /// Active tunnels of any kind in `kinds` touching any drawer in
    /// `drawerIds` on the side `direction` names, in `filedAt` then id
    /// order, in one batched read. Ids compare case-insensitively: either
    /// UUID spelling reaches the tunnels the estate stored in the other.
    /// Delegates to `DrawerStore.activeTunnels(kinds:touching:direction:)`.
    public func activeTunnels(
        kinds: Set<TunnelKind>,
        touching drawerIds: [String],
        direction: TunnelReadDirection
    ) async throws -> [Tunnel] {
        try await store.activeTunnels(kinds: kinds, touching: drawerIds, direction: direction)
    }

    /// Active non-tombstoned tunnels whose `targetDrawerId` equals `drawerId`.
    ///
    /// Mirror of `activeTunnelsFrom(drawerId:)` for the incoming direction.
    /// Delegates to `DrawerStore.activeTunnelsTo`.
    public func activeTunnelsTo(drawerId: String) async throws -> [Tunnel] {
        try await store.activeTunnelsTo(drawerId: drawerId)
    }
}
