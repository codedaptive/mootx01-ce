import Foundation

extension Estate {

    // MARK: - Drawer enumeration

    /// Enumerate every drawer in the estate. Used by cross-row
    /// consumers (e.g. GLK's `feedAuditLog`) that need to walk the
    /// substrate's contents without a query frame. Delegates to the
    /// underlying store's `allDrawers()`.
    public func allDrawers() async throws -> [Drawer] {
        try await store.allDrawers()
    }

    /// Up to `limit` drawers in the estate (including tombstoned rows), in
    /// `(eventTime, content, id)` ascending order, fully hydrated. Delegates
    /// to the store's bounded scan `allDrawers(hydrationLevel: .full,
    /// limit:)`, which applies the `LIMIT` at the storage tier so the I/O is
    /// O(min(N_estate, limit)), not O(N_estate)-then-truncate.
    ///
    /// `.full` hydration is deliberate: the maintenance reader inspects each
    /// drawer's state and tombstone fields, so the content blob is read too —
    /// no projection that could drop a field the scan needs. Passing `nil`
    /// reads the full corpus, identical to `allDrawers()`.
    ///
    /// Used by GLK to give the maintenance reader a bounded scan without
    /// NeuronKit reaching the store directly (B-1).
    public func allDrawers(limit: Int?) async throws -> [Drawer] {
        try await store.allDrawers(hydrationLevel: .full, limit: limit)
    }

    /// All drawers in the estate at the requested hydration level, in
    /// `(eventTime, content, id)` ascending order.
    ///
    /// This overload exposes `DrawerStore.allDrawers(hydrationLevel:limit:)` through
    /// the `Estate` boundary so callers outside LocusKit (e.g. GeniusLocusKit) can
    /// request a no-blob projection without reaching around the estate actor. At
    /// `.structured` or `.bitmapOnly`, the `content` column is NOT fetched from
    /// storage — all other columns (including `id`, `eventTime`, `filedAt`,
    /// `adjectiveBitmap`, `operationalBitmap`) are returned intact.
    ///
    /// Use `.structured` when you need drawer metadata (e.g. `id`, `eventTime`)
    /// without content blobs. Use `.full` only when content is required.
    ///
    /// Passing `nil` for `limit` scans the whole corpus. Passing a value applies
    /// `LIMIT` at the storage tier (O(min(N_estate, limit))).
    public func allDrawers(
        hydrationLevel: HydrationLevel,
        limit: Int?
    ) async throws -> [Drawer] {
        try await store.allDrawers(hydrationLevel: hydrationLevel, limit: limit)
    }

    /// Active, non-dataset IDs in deterministic `(filedAt, content, id)` order.
    /// The store applies `limit` before any content body is materialized.
    public func activeCorpusContentIDs(limit: Int) async throws -> [String] {
        try await store.activeCorpusContentIDs(limit: limit)
    }

    /// Bounded page of active (non-tombstoned) drawers ordered by `id`
    /// ascending, optionally starting strictly after `afterID`. Exposes
    /// `DrawerStore.activeDrawersAfter(id:limit:)` through the `Estate`
    /// boundary so GeniusLocusKit's `reindexMissing` backfill can walk the
    /// drawers table in bounded, cursor-advancing pages instead of
    /// reloading the full table on every pass.
    ///
    /// - Parameters:
    ///   - afterID: exclusive lower bound on `id`; `nil` starts from the
    ///     beginning of the table.
    ///   - limit: maximum rows to return; `LIMIT` is applied at the
    ///     storage tier.
    public func activeDrawersAfter(id afterID: String?, limit: Int) async throws -> [Drawer] {
        try await store.activeDrawersAfter(id: afterID, limit: limit)
    }

    /// The set of lineage IDs whose rows have been permanently erased (cluster C:
    /// `tombstonedAt IS NOT NULL`). Delegates to `DrawerStore.tombstonedLineageIDs()`,
    /// which reads the `lineageID` column directly via a storage-tier `.isNotNull`
    /// predicate without a full row decode — avoiding any timestamp-format sensitivity.
    ///
    /// Used by GLK's `tombstonedLineageIDs` passthrough so VaultKit can detect
    /// erased lineages without importing LocusKit directly (B-1).
    public func tombstonedLineageIDs() async throws -> Set<UUID> {
        try await store.tombstonedLineageIDs()
    }

    /// Which of `lineageIDs` the estate already carries — any drawer row of
    /// any kind — by indexed lookup of only those lineages. Delegates to
    /// `DrawerStore.occupiedLineageIDs(among:)`.
    ///
    /// Used by GLK's `occupiedLineageIDs` passthrough so VaultKit's JSON-import
    /// resume check costs O(records in the seed), not O(estate) (B-1).
    public func occupiedLineageIDs(among lineageIDs: [UUID]) async throws -> LineageOccupancy {
        try await store.occupiedLineageIDs(among: lineageIDs)
    }

    /// Every drawer row, fully hydrated, carrying one of `lineageIDs`, of any
    /// state. Delegates to `DrawerStore.drawers(carryingLineages:)`.
    ///
    /// Used by GLK's `drawers(in:carryingLineages:)` passthrough so VaultKit's
    /// resumable JSON import can compare the rows of already-present
    /// lineages with the seed (B-1).
    public func drawers(carryingLineages lineageIDs: [UUID]) async throws -> [Drawer] {
        try await store.drawers(carryingLineages: lineageIDs)
    }
}
