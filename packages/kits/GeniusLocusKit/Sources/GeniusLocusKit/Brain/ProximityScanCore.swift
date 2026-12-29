
import Foundation
import LocusKit
import SynapseKit
import CorpusKit

/// Shared inner loop for the two-lane kNN proximity scan.
///
/// Both `VectorSimilaritySignal.proximityPass` and `GeniusLocusKit.associateSweep`
/// delegate here so the scan logic lives in exactly one place.
///
/// The core does NOT filter against existing associations — that responsibility
/// stays with the caller (signal uses an async `edgeChecker` closure;
/// `associateSweep` builds a settled set from `estate.allAssociations()`).
///
/// Two lanes are mined (same split as `huntContradictions`):
///   - Lane 1: drawer-keyed rows under the caller's `modelID`.
///   - Lane 2: drawer-keyed rows under the corpus provider's own model ID,
///     when a corpus is supplied. The corpus engine keys every row by
///     Drawer ID directly, so no chunk→drawer remap is needed.
///
/// Neighbour reads go through `LiveContentFilter`, so a CorpusKit-tombstoned
/// drawer is never a neighbour; callers drop tombstoned probes before the scan.
///
/// Pair key: lexicographically smaller ID first, so (A,B) and (B,A) map
/// to the same element in the within-pass dedup set.
internal enum ProximityScanCore {

    /// Neighbours requested per probe via `findNearest`. Shared constant so
    /// `VectorSimilaritySignal` and `associateSweep` use identical k.
    static let neighboursPerProbe = 5

    /// Canonical pair key used for within-pass dedup and settled-set lookup.
    ///
    /// Produces the same string for (a, b) and (b, a) by placing the
    /// lexicographically smaller ID first.
    static func pairKey(_ a: String, _ b: String) -> String {
        a < b ? "\(a)||\(b)" : "\(b)||\(a)"
    }

    /// Execute one two-lane kNN proximity scan over the given probe item IDs.
    ///
    /// Returns candidate pairs with within-pass symmetric dedup applied.
    /// Does NOT filter against existing associations — callers apply their
    /// own settled-set or edge-checker filter on the returned array.
    ///
    /// - Parameters:
    ///   - vectorStore: The estate's `VectorStore`.
    ///   - itemIDs: Pre-fetched probe set (typically from `recentItemIDs(limit:)`).
    ///   - modelID: Embedding model for the drawer-keyed lane (Lane 1).
    ///   - proximityThreshold: Maximum Hamming distance (0-256) for a pair to qualify.
    ///   - corpus: Optional corpus engine for Lane 2. `nil` scans Lane 1 only.
    ///   - live: The estate's tombstone filter; every neighbour read drops the
    ///     content CorpusKit has tombstoned and widens to fill its limit.
    ///   - neighboursPerProbe: kNN k value. Defaults to `ProximityScanCore.neighboursPerProbe`.
    /// - Returns: Unique candidate pairs `(a: String, b: String)` sorted with
    ///   a < b, plus the count of (probe, lane) scans abandoned as non-unique
    ///   (ladder rung 4 — see `ladderNeighbours`).
    static func candidates(
        in vectorStore: VectorStore,
        itemIDs: [String],
        modelID: String,
        proximityThreshold: Int,
        corpus: CorpusContentEngine?,
        live: LiveContentFilter,
        neighboursPerProbe: Int = ProximityScanCore.neighboursPerProbe
    ) async -> (pairs: [(a: String, b: String)], nonUniqueProbes: Int) {
        var result: [(a: String, b: String)] = []
        var nonUniqueProbes = 0
        // Track seen pairs as canonical-key strings to deduplicate (A,B) vs
        // (B,A) from symmetric findNearest results. Both lanes key on DRAWER ids.
        var seenPairs: Set<String> = []

        // Lane 1 — drawer-keyed rows under the caller's `modelID`. Rows whose
        // item is not in this lane fail `getVector` and fall through silently.
        for itemID in itemIDs {
            // getVector returns Engram? — try? flattens to nil on failure so
            // the guard skips rows with no vector in this lane.
            guard let probeEngram = try? await vectorStore.getVector(
                itemID: itemID, modelID: modelID) else { continue }

            let ladder = await ladderNeighbours(units: neighboursPerProbe) { limit in
                try await live.nearest(
                    in: vectorStore, probe: probeEngram, modelID: modelID, limit: limit)
            }
            if ladder.nonUnique { nonUniqueProbes += 1 }

            for match in ladder.matches {
                guard match.itemID != itemID else { continue }
                guard match.distance <= proximityThreshold else { continue }

                let key = pairKey(itemID, match.itemID)
                guard seenPairs.insert(key).inserted else { continue }

                result.append(
                    (a: min(itemID, match.itemID),
                     b: max(itemID, match.itemID)))
            }
        }

        // Lane 2 — the corpus provider's drawer-keyed rows. The engine keys
        // every vector row by DRAWER ID, so a hit's itemID is the owning
        // drawer directly — no chunk→drawer remap and no same-drawer chunk
        // collapse. Mirrors VectorSimilaritySignal Lane 2.
        if let corpus {
            let corpusModelID = await corpus.modelID
            for itemID in itemIDs {
                guard let probeEngram = try? await vectorStore.getVector(
                    itemID: itemID, modelID: corpusModelID) else { continue }
                let ladder = await ladderNeighbours(units: neighboursPerProbe) { limit in
                    try await live.nearest(
                        in: vectorStore, probe: probeEngram, modelID: corpusModelID, limit: limit)
                }
                if ladder.nonUnique { nonUniqueProbes += 1 }
                for match in ladder.matches {
                    guard match.itemID != itemID,
                          match.distance <= proximityThreshold else { continue }
                    let key = pairKey(itemID, match.itemID)
                    guard seenPairs.insert(key).inserted else { continue }
                    result.append(
                        (a: min(itemID, match.itemID),
                         b: max(itemID, match.itemID)))
                }
            }
        }

        return (result, nonUniqueProbes)
    }
}
