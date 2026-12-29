import CorpusKit
import EngramLib
import Foundation
import SynapseKit

/// CorpusKit's tombstone rule for the GLK reads that take drawer ids from the
/// shared `VectorStore` or from LocusKit (CORPUSKIT_SPEC I-25, ruling R-71).
///
/// CorpusKit's remove path tombstones the content in `corpus_index_state` and
/// deletes its vector rows, except in a representation family another consumer
/// claims: those rows stay until the last claim is released. LocusKit visibility
/// still admits a tombstoned drawer, so a GLK read keyed by drawer id asks
/// CorpusKit which ids are tombstoned (`CorpusIndexStateStore.removedContentIDs(among:)`,
/// one batched read per pass) and drops them before any scoring, ranking or cut.
///
/// Drawer-keyed rows only. Fact-keyed span rows and container-centroid rows
/// (keyed by node id) sit outside CorpusKit's content domain and are not
/// filtered here; the drawers behind a container read are filtered where its
/// cohort is built (`containerCohorts`, `updateLaneCentroids`). The lexical
/// (BM25) and float lanes are CorpusKit reads that already drop tombstoned ids,
/// so GLK does not filter their hits again.
///
/// `indexState` is the estate Corpus's index state, registered when the estate
/// opens with a Corpus (`registerCorpusIndexState(_:for:)`). Without one there
/// is no CorpusKit tombstone to honour, and every read passes through unchanged
/// with no extra read.
struct LiveContentFilter: Sendable {
    let indexState: CorpusIndexStateStore?

    /// The members of `ids` CorpusKit has tombstoned. One batched read; an
    /// empty set, or no index state, reads nothing.
    ///
    /// A failed read is rethrown as `CorpusKitError.storeUnavailable`, whatever
    /// the store threw, so a lane can tell a failed tombstone read from a failed
    /// vector read: SynapseKit does not depend on CorpusKit and cannot throw a
    /// `CorpusKitError`. Cancellation passes through unchanged.
    func removed(among ids: Set<String>) async throws -> Set<String> {
        guard let indexState, !ids.isEmpty else { return [] }
        do {
            return try await indexState.removedContentIDs(among: ids)
        } catch {
            if error is CancellationError { throw error }
            throw CorpusKitError.storeUnavailable("corpus index state read failed: \(error)")
        }
    }

    /// `ids` without their tombstoned members, in their order. Probe samples
    /// (`recentItemIDs`) and pools read from the store pass through here.
    func live(_ ids: [String]) async throws -> [String] {
        let removed = try await removed(among: Set(ids))
        return removed.isEmpty ? ids : ids.filter { !removed.contains($0) }
    }

    /// A named scope without its tombstoned members, taken out before the
    /// scope's rows are read. A scoped read never widens: the scope is already
    /// the whole candidate set, as in CorpusKit's scoped float reads.
    func live(scope: Set<String>) async throws -> Set<String> {
        scope.subtracting(try await removed(among: scope))
    }

    /// The nearest `limit` live matches of `probe` under `modelID`, in the
    /// store's order (`VectorStore.findNearest`).
    ///
    /// Limit rule, as CorpusKit's recall: the store is read at `limit` first;
    /// when tombstoned rows leave fewer than `limit` live matches and the read
    /// came back full, `k` doubles and the store is read again. A short read
    /// means the lane is exhausted, so the widening ends there. Starting at
    /// `limit` keeps the read unchanged on an estate with no tombstones.
    func nearest(
        in store: VectorStore, probe: Engram, modelID: String, limit: Int,
        metric: DenseMetric = .binary(.hamming)
    ) async throws -> [VectorMatch] {
        guard indexState != nil, limit > 0 else {
            return try await store.findNearest(probe: probe, modelID: modelID, limit: limit, metric: metric)
        }
        var k = limit
        while true {
            let matches = try await store.findNearest(probe: probe, modelID: modelID, limit: k, metric: metric)
            let removed = try await removed(among: Set(matches.map(\.itemID)))
            let live = removed.isEmpty ? matches : matches.filter { !removed.contains($0.itemID) }
            // `k > Int.max / 2` stops the doubling before it overflows.
            if live.count >= limit || matches.count < k || k > Int.max / 2 {
                return Array(live.prefix(limit))
            }
            k *= 2
        }
    }
}
