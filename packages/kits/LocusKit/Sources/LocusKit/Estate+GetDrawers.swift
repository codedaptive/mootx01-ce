import Foundation

extension Estate {

    /// Batch by-id drawer load. Returns the drawers matching `ids` in
    /// unspecified order, omitting ids with no row, via a single indexed
    /// `IN` query per chunk rather than a full-estate scan. The O(candidates)
    /// hydration path for recall's BM25/vector frontier. Tombstoned rows are
    /// returned unfiltered; callers apply their own liveness guard. Delegates
    /// to the underlying store's `getDrawers(ids:)`.
    public func getDrawers(ids: [String]) async throws -> [Drawer] {
        try await store.getDrawers(ids: ids)
    }

    /// Batch by-id drawer load at a chosen hydration level — the dense-first
    /// candidate-pool path. At `.structured`/`.bitmapOnly` the content blob is
    /// projected away and never read from storage (the returned drawers carry
    /// `content == ""`); at `.full` it reads every column. Delegates to the
    /// store's `getDrawers(ids:hydrationLevel:)`.
    public func getDrawers(ids: [String], hydrationLevel: HydrationLevel) async throws -> [Drawer] {
        try await store.getDrawers(ids: ids, hydrationLevel: hydrationLevel)
    }

    /// FRAME-AWARE by-id load. Loads `ids` by row, then applies the frame's
    /// bitmap/structured/content filter chain (via `BitmapEvaluator`, the exact
    /// pipeline `recall(_:now:)` runs) so the returned `admissible` set is precisely
    /// the frame-filtered subset of `ids` — identical semantics to running a
    /// `recall(_:now:)` scan and intersecting with `ids`, but as an O(candidates)
    /// by-id load rather than an O(estate) scan.
    ///
    /// This is the capability GLK's RecallDirector needs to build its
    /// `drawerIndex` honoring the actual recall frame, so that the BM25/vector
    /// corpus lanes drop exactly the candidates the frame state filter excludes
    /// (e.g. `.withdrawn` under the default `.currentlyBelieve`) — and STILL
    /// surface them when the frame overrides to `.usedToBelieve`.
    ///
    /// The returned `loadedIDs` set reports every id whose row was physically
    /// returned by storage, REGARDLESS of whether it passed the frame filter.
    /// Callers use the distinction to gate a drop: an id that loaded but is
    /// absent from `admissible` failed the frame filter (drop it); an id absent
    /// from BOTH `admissible` and `loadedIDs` did not load (e.g. a transient
    /// partial read) and must be DEGRADED gracefully, never dropped. Tombstone
    /// exclusion is always enforced by `BitmapEvaluator` independent of the
    /// chain, so a tombstoned row never appears in `admissible`.
    ///
    /// `hydrationLevel` controls the body read. When the frame's chain carries a
    /// `.contentMatches` predicate the load is forced to `.full` so the substring
    /// match has the body; otherwise the caller's level is honored (`.structured`
    /// keeps the body-free fast path). A `.bitmapOnly` caller's admissible rows
    /// carry `content == ""` even when the predicate forced the `.full` load: the
    /// body is cleared AFTER evaluation, never before it (spec B-6).
    public func getDrawers(
        ids: [String],
        matchingFrame frame: RecallFrame,
        hydrationLevel: HydrationLevel
    ) async throws -> FrameFilteredDrawers {
        // Content-tier predicates need the body for the substring match; force
        // .full in that case so the frame is evaluated faithfully. Otherwise the
        // caller's chosen level stands (the dense-first lanes load .structured).
        let needsContent = BitmapEvaluator.chainHasContentPredicate(frame.filterChain)
        let loadLevel: HydrationLevel = needsContent ? .full : hydrationLevel
        let loaded = try await store.getDrawers(ids: ids, hydrationLevel: loadLevel)
        let loadedIDs = Set(loaded.map(\.id))
        // Resolve wing/room names when the frame contains structured name
        // filters (.inWing, .inRoom). Without this, the evaluator's
        // structured tier sees empty names and excludes all drawers.
        let nodeNames: [String: (wing: String, room: String)]
        if BitmapEvaluator.chainHasStructuredNameFilter(frame.filterChain) {
            let parentIds = Set(loaded.map(\.parentNodeId))
            nodeNames = try await store.resolveNodeNames(parentNodeIds: Array(parentIds))
        } else {
            nodeNames = [:]
        }
        // Run the exact recall filter pipeline over the loaded rows. asOf-based
        // historical reconstruction is honored too (BitmapEvaluator reads the
        // audit log via `store`), so a frame's `asOf` projects the same state
        // it would on the full recall path.
        let evaluation = try await BitmapEvaluator.evaluateResult(
            frame: frame, drawers: loaded, store: store, nodeNames: nodeNames)
        let admissible = hydrationLevel == .bitmapOnly
            ? evaluation.rows.map(\.contentCleared) : evaluation.rows
        return FrameFilteredDrawers(admissible: admissible, loadedIDs: loadedIDs,
                                    withheldBySensitivity: evaluation.withheldBySensitivity)
    }

    /// Hydrate exactly these IDs and count only default-sensitivity exclusions.
    /// Rejected rows and loaded-ID information remain inside LocusKit.
    /// Loads at `hydrationLevel`, `.full` when the chain holds a content
    /// predicate, exactly as `getDrawers(ids:matchingFrame:hydrationLevel:)`
    /// does; a `.bitmapOnly` caller's rows carry `content == ""`, cleared after
    /// evaluation (spec B-6).
    public func hydrateWithSensitivityCount(
        ids: [String], matchingFrame frame: RecallFrame, hydrationLevel: HydrationLevel
    ) async throws -> BitmapEvaluationResult {
        let loadLevel: HydrationLevel = BitmapEvaluator.chainHasContentPredicate(frame.filterChain)
            ? .full : hydrationLevel
        let loaded = try await store.getDrawers(ids: ids, hydrationLevel: loadLevel)
        let nodeNames = try await store.resolveNodeNames(
            parentNodeIds: Array(Set(loaded.map(\.parentNodeId))))
        let evaluation = try await BitmapEvaluator.evaluateResult(
            frame: frame, drawers: loaded, store: store, nodeNames: nodeNames)
        guard hydrationLevel == .bitmapOnly else { return evaluation }
        return BitmapEvaluationResult(rows: evaluation.rows.map(\.contentCleared),
                                      withheldBySensitivity: evaluation.withheldBySensitivity)
    }

    /// LATE BODY HYDRATION — read the full content blob for a specific id set.
    /// This is the dense-first hydration capability: the candidate pool is
    /// loaded body-free (`.structured`), selection runs on the dense signal,
    /// and only the survivor/returned ids are passed here to materialize their
    /// bodies. A thin alias of the `.full` by-id load, named for intent so
    /// callers (RecallDirector, and via a GLK-owned closure the higher lanes)
    /// read as "hydrate these bodies now." Tombstoned rows are returned
    /// unfiltered; callers apply their own liveness guard.
    public func hydrateBodies(ids: [String]) async throws -> [Drawer] {
        try await store.getDrawers(ids: ids, hydrationLevel: .full)
    }
}
