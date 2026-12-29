import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// PreciseRecall — the precise-recall recipe and the ablation harness's
/// executor. It runs a coarse GLK fetch, re-ranks the pool by a named
/// reduction composition, and bounds the result. The re-rank surfaces the
/// exact answer above its near-duplicate distractors.
///
/// The ascent (SPEC § 7 B-1/B-2 — pure sequencing; the recipe owns no
/// math and no substrate state):
///   a. GLK FETCH (coarse grab): a `GLKRecallRequest` in `.unionBest` mode
///      with `.raw` scoring over a candidate pool (`pool`, default 30).
///      `.unionBest` fuses LocusKit and CorpusKit (BM25 and vector). `.raw`
///      does not prune the pool, so the true target stays in it. Every hit
///      carries its dense signal: the `RecallScoreVector` (integer Hamming
///      distance, per-lane bm25/vector/coOccurrence) and the drawer's lattice
///      anchor.
///   b. REDUCTION COMPOSITION (the precision step): each pooled hit becomes a
///      `NeuronKit.ReductionCandidate` carrying its dense signal and content.
///      The named composition (`composition`, default `text`) scores and
///      re-ranks the pool. The `CompositionGrid` names are the ablation
///      surface: text-only, hamming-only, tokenExact-only, hamming+tokenExact,
///      weighted-all, and so on. The default `text` is the text-only re-rank
///      (`queryPrecision`). Unknown names are rejected by the caller, for
///      example RecipeTools, not by the recipe.
///   c. BOUNDED REDUCE: the composition returns the top `limit`. It re-orders
///      the coarse pool and truncates to `limit`. It never prunes the pool
///      below `limit`.
///
/// Read-only (B-6, I-6). Deterministic: the composition fold is a pure
/// function of (query, candidates), and the recipe never calls `Date()` in the
/// ranking path.
public enum PreciseRecall {

    /// Default coarse candidate pool size. Generous enough that the true
    /// target is in the pool (recall), bounded so the re-rank stays cheap.
    public static let defaultPool = 30

    /// Coarse-grab `pool` candidates for `query`, re-rank them by the named
    /// reduction `composition`, and return the top `limit`.
    ///
    /// - Parameters:
    ///   - kit: the GeniusLocusKit actor the recall verb dispatches through.
    ///   - handle: the estate to recall against.
    ///   - query: the search query text (drives BM25 + vector).
    ///   - filter: the recall filter chain entry (e.g. `.unconfirmed`).
    ///   - limit: how many ranked matches to return.
    ///   - pool: coarse candidate pool size, raised to at least `limit`. Defaults
    ///     to `defaultPool`.
    ///   - composition: the named reduction composition from
    ///     `NeuronKit.CompositionGrid` (e.g. "hamming+tokenExact", "weighted-all").
    ///     Defaults to `text`, and a `nil` name selects it. Callers that need strict
    ///     validation (e.g. MCP tool surfaces) MUST check `CompositionGrid.names`
    ///     and reject unknown names at the boundary. The recipe does not throw on an
    ///     unrecognised name. Each grid composition is one ablation column.
    ///   - now: the caller's instant. Every GLK recall the recipe makes runs at
    ///     it; GLK uses it for the lanes, the fetch window and the trace stamps.
    /// - Returns: up to `limit` matches, descending by composition precision.
    /// - Throws: any upstream GLK recall error, unchanged.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        pool: Int = defaultPool,
        composition: String? = nil,
        now: Date
    ) async throws -> [PreciseMatch] {
        try await run(reads: kit, handle: handle, query: query, filter: filter,
                      limit: limit, pool: pool, composition: composition, now: now)
    }
}
