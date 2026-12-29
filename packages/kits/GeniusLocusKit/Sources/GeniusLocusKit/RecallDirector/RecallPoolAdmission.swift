import LocusKit

/// The unionBest candidate pool's admission: one slot per distinct candidate
/// any lane proposed (GENIUSLOCUSKIT_SPEC § The Ranker, Rows), bounded only by
/// the denial-of-service ceiling `GeniusLocusKit.recallPoolCeiling`. The rule is
/// deterministic: the same lane lists give the same admitted set, the same
/// dropped ids in the same order, and the same log line.
///
/// The ceiling never binds in normal use (see `recallPoolCeiling` for the
/// arithmetic). When it does, the drop is deterministic and logged:
///
/// 1. Lanes are walked in the fixed merge order locus, graph, bm25, hamming,
///    dense (the order `RecallCandidateBuffer.laneRankKeys` names them).
/// 2. Within a lane: locus and graph in their rank order (both are rank
///    lists already); bm25, hamming and dense by score descending under IEEE
///    total order, ties by id ascending, so the order does not depend on how
///    a store broke ties.
/// 3. The first `ceiling` distinct ids are admitted; every later distinct id
///    is dropped, in walk order. Nothing is dropped silently: the caller logs
///    `logLine` and records the dropped count on the fetch.
struct RecallPoolAdmission: Equatable {
    /// Distinct ids the lanes proposed, before the ceiling.
    let proposed: Int
    /// The ceiling the admission ran under.
    let ceiling: Int
    /// Ids beyond the ceiling, in walk order. Empty in normal use.
    let dropped: [String]
    /// The admitted ids when anything was dropped; nil means every proposal
    /// was admitted (the normal case, which builds no extra set).
    private let admitted: Set<String>?

    /// Whether the pool holds `id` (a proposal that was not dropped).
    func admits(_ id: String) -> Bool { admitted?.contains(id) ?? true }

    /// The number of distinct ids the pool holds.
    var admittedCount: Int { proposed - dropped.count }

    /// The log line for a drop at the ceiling, nil when nothing was dropped.
    /// The wording is a fixed contract: change it only as a deliberate contract change.
    var logLine: String? {
        guard let first = dropped.first else { return nil }
        return "unionBest pool ceiling reached: \(proposed) distinct proposals, ceiling \(ceiling), "
            + "\(dropped.count) dropped (walk order locus, graph, bm25, hamming, dense; first dropped \(first))"
    }

    /// Admit the lanes' proposals under `ceiling` by the rule in the type
    /// header. `locus` and `graph` are ids in rank order; `bm25`, `hamming`
    /// and `dense` are `(id, score)` lists in any order (a lane may list an id
    /// more than once; the first occurrence in walk order counts).
    static func admit(
        locus: [String], graph: [String],
        bm25: [(id: String, score: Float)], hamming: [(id: String, score: Float)],
        dense: [(id: String, score: Float)], ceiling: Int
    ) -> RecallPoolAdmission {
        // The normal path: count the distinct proposals and stop when they
        // fit, without sorting anything.
        var distinct = Set<String>(locus)
        distinct.formUnion(graph)
        for list in [bm25, hamming, dense] { for entry in list { distinct.insert(entry.id) } }
        let proposed = distinct.count
        if proposed <= ceiling {
            return RecallPoolAdmission(proposed: proposed, ceiling: ceiling, dropped: [], admitted: nil)
        }

        // The drop path: walk the lanes in the fixed order. Score descending
        // under IEEE total order, ties by id ascending.
        func byScore(_ list: [(id: String, score: Float)]) -> [String] {
            list.sorted { a, b in
                let aBelowB = a.score.isTotallyOrdered(belowOrEqualTo: b.score)
                let bBelowA = b.score.isTotallyOrdered(belowOrEqualTo: a.score)
                // Strictly ordered: the higher score first. Equal under the
                // total order: the lower id first.
                if aBelowB != bBelowA { return bBelowA }
                return a.id < b.id
            }.map(\.id)
        }
        let walk = locus + graph + byScore(bm25) + byScore(hamming) + byScore(dense)
        var seen = Set<String>()
        seen.reserveCapacity(proposed)
        var admitted = Set<String>()
        admitted.reserveCapacity(ceiling)
        var dropped: [String] = []
        for id in walk where seen.insert(id).inserted {
            if admitted.count < ceiling { admitted.insert(id) } else { dropped.append(id) }
        }
        return RecallPoolAdmission(proposed: proposed, ceiling: ceiling, dropped: dropped, admitted: admitted)
    }
}
