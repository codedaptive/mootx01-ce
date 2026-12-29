import Foundation

extension Estate {

    // MARK: - Dreaming substrate reads

    /// Recall-trace rows whose `recalledAt` falls in `[since, now]`. The
    /// two-sided window the dreaming daemon uses when it mines the reward
    /// signal for a cycle. Delegates to `DrawerStore.recentRecallTraces`.
    public func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] {
        try await store.recentRecallTraces(since: since, now: now)
    }

    /// The recall-trace row with `id`, or nil when no row has that id. Delegates to `DrawerStore.getRecallTrace(id:)`.
    public func getRecallTrace(id: String) async throws -> RecallTraceItem? {
        try await store.getRecallTrace(id: id)
    }

    /// Insert recall-trace rows directly. The scored-recall path records
    /// traces itself (opt-in); this forwarder exists for the maintenance
    /// surfaces that must SEED trace state — dream-cycle tooling and the
    /// aging-gate tests (D3: the consolidation quiet clock reads
    /// these rows). Delegates to `DrawerStore.insertRecallTraces`. The
    /// caller's `now` stamps the source transaction.
    public func insertRecallTraces(_ items: [RecallTraceItem], now: Date) async throws {
        try await store.insertRecallTraces(items, now: now)
    }

    /// Write end-of-day tournament ratings (one `insert or replace` per
    /// row keyed on `drawer_id`). Delegates to `DrawerStore.upsertRecallRatings`.
    public func upsertRecallRatings(_ ratings: [RecallRating]) async throws {
        try await store.upsertRecallRatings(ratings)
    }

    /// Tournament ratings for `ids`, keyed by drawer id; ids without a
    /// `recall_ratings` row are absent. Delegates to `DrawerStore.recallRatings`.
    public func recallRatings(ids: [String]) async throws -> [String: RecallRating] {
        try await store.recallRatings(ids: ids)
    }

    /// §3.2: atomically capture a vague drawer, write its
    /// `_consolidated_from` tunnels, and mark every constituent
    /// `representedByVague` — one serializable commit. Delegates to
    /// `DrawerStore.consolidateTransactionally`, then applies container
    /// coverage. A coverage error does not roll back the source commit.
    public func consolidateTransactionally(
        vagueDrawer: Drawer,
        constituentIDs: [String],
        addedBy: String,
        now: Date
    ) async throws {
        try await store.consolidateTransactionally(
            vagueDrawer: vagueDrawer,
            constituentIDs: constituentIDs,
            addedBy: addedBy,
            now: now)
        let names = try await store.resolveNodeNames(parentNodeIds: [vagueDrawer.parentNodeId])
        let resolved = names[vagueDrawer.parentNodeId] ?? (wing: "", room: "")
        try await containerFP.orIn(
            wing: resolved.wing, room: resolved.room,
            adjective: vagueDrawer.adjectiveBitmap,
            operational: vagueDrawer.operationalBitmap,
            provenance: vagueDrawer.provenance,
            now: now)
    }

    /// §4.4 hop 2: the constituent drawer IDs reachable through a
    /// vague item's active `_consolidated_from` tunnels. Delegates to
    /// `DrawerStore.constituentIDsForVagueItem`.
    public func vagueConstituents(of vagueDrawerID: String) async throws -> [String] {
        try await store.constituentIDsForVagueItem(vagueDrawerID: vagueDrawerID)
    }

    /// §5.1: fold-in reconsolidation — capture the regenerated vague
    /// version in the prior's OWN lineage (the one legitimate supersession),
    /// atomically with tunnels to the enlarged constituent set, bit-21 marks
    /// and the gate-validated predecessor flip. Delegates to
    /// `DrawerStore.foldInTransactionally`, then applies container coverage.
    /// A coverage error does not roll back the source commit.
    public func foldInTransactionally(
        vagueV2: Drawer,
        priorVagueID: String,
        enlargedConstituentIDs: [String],
        addedBy: String,
        now: Date
    ) async throws {
        try await store.foldInTransactionally(
            vagueV2: vagueV2,
            priorVagueID: priorVagueID,
            enlargedConstituentIDs: enlargedConstituentIDs,
            addedBy: addedBy,
            now: now)
        let names = try await store.resolveNodeNames(parentNodeIds: [vagueV2.parentNodeId])
        let resolved = names[vagueV2.parentNodeId] ?? (wing: "", room: "")
        try await containerFP.orIn(
            wing: resolved.wing, room: resolved.room,
            adjective: vagueV2.adjectiveBitmap,
            operational: vagueV2.operationalBitmap,
            provenance: vagueV2.provenance,
            now: now)
    }

    /// Delete recall-trace rows whose `recalledAt` is strictly before
    /// `cutoff`. Returns the number of rows deleted.
    ///
    /// Called by the dreaming daemon after each reward sweep to keep the
    /// recall_trace table bounded. The cutoff must be derived from the
    /// caller's deterministic `now` — never from `Date()` inside an engine.
    ///
    /// - Parameter cutoff: rows with `recalledAt < cutoff` are deleted.
    /// - Returns: the number of rows deleted.
    @discardableResult
    public func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int {
        try await store.pruneRecallTraces(olderThan: cutoff)
    }

    /// Bulk-mark trace rows for a drawer target within a time window.
    ///
    /// Delegates to `DrawerStore.markRecallTracesUsed(target:since:now:)`.
    /// Called by the GLK `markRecallUsed` verb on behalf of ARIA — ARIA
    /// decides "drawer D was used", GLK routes it here. Returns the number
    /// of rows whose `used` bit was flipped.
    ///
    /// - Parameters:
    ///   - target: drawer id whose live trace rows to mark.
    ///   - since:  lower bound (inclusive) of the time window.
    ///   - now:    upper bound (inclusive) of the time window.
    @discardableResult
    public func markRecallTracesUsed(target: String, since: Date, now: Date) async throws -> Int {
        try await store.markRecallTracesUsed(target: target, since: since, now: now)
    }
}
