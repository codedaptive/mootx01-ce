import Foundation
import LocusKit
import NeuronKit

extension SessionHybridFusion {

    // MARK: - Boost application

    /// Apply temporal and speaker boosts as a secondary sort key over the
    /// hybridRecall-ranked drawer list.
    ///
    /// The primary sort key is the hybridRecall rank (index in `drawers`).
    /// The secondary key is the sum of temporal + speaker boost deltas, each
    /// in [0, boostMax]. Boosted score = `baseScore + boostDelta` where
    /// `baseScore = 1.0 / Double(rank + 61)` (RRF k=60 convention). Equal boosted
    /// scores are not guaranteed to keep hybridRecall order (see the sort).
    ///
    /// The sort does not enforce the evidence gate. See the SessionHybridFusion.swift header.
    ///
    /// - Parameter drawers: The MMR-reranked list from hybridRecall, in
    ///   evidence-first order. May be empty.
    /// - Parameter filter: The caller's filter, used to extract the temporal
    ///   window. No temporal boost if no temporal bounds present.
    /// - Parameter query: The raw query string, used for self-reference
    ///   detection. No speaker boost if no self-reference detected.
    /// - Parameter limit: The caller's result cap.
    /// - Returns: Up to `limit` ranked drawers with boost applied.
    static func boost(
        drawers: [Drawer],
        filter: Filter,
        query: String,
        limit: Int
    ) -> [(drawer: Drawer, score: Double)] {
        guard !drawers.isEmpty else { return [] }

        // Extract temporal window from the filter chain. Nil means inactive.
        let temporalWindow = extractTemporalWindow(from: filter)

        // Detect self-reference in the query. False means inactive.
        let applySpeak = isSelfReferenceQuery(query)

        // Build (drawer, boostedScore) pairs. The baseScore comes from the
        // hybridRecall rank (lower rank = higher relevance). The boost delta
        // is computed from the drawer's own fields without any Date() call.
        var scored: [(drawer: Drawer, score: Double)] = drawers
            .enumerated()
            .map { (rank, drawer) in
                // RRF base score with k=60 damping — same convention as
                // NeuronKit's HybridRecallEngine.
                let baseScore = 1.0 / Double(rank + 61)

                // Temporal boost: full boost if inside window, zero otherwise.
                // Active only when the filter chain contained temporal bounds.
                var delta = 0.0
                if let window = temporalWindow {
                    let inWindow = isInsideWindow(
                        drawer.eventTime,
                        start: window.start,
                        end: window.end)
                    if inWindow {
                        delta += temporalBoostMax
                    }
                }

                // Speaker-aware boost: boost MCP-agent-authored drawers when
                // the query references the assistant's prior statements.
                // The .mcpAgent channel is stamped by ToolDispatch/MemoryToolAdapter
                // at capture time (provenanceChannel: .mcpAgent, bits 6–11 of
                // the provenance bitmap per Provenance.swift § Drawer accessors).
                if applySpeak && drawer.channel == .mcpAgent {
                    delta += speakerBoostMax
                }

                return (drawer: drawer, score: baseScore + delta)
            }

        // Sort by boosted score, descending. Swift's sort() documents no stability
        // guarantee, so equal scores are not guaranteed to keep hybridRecall order.
        scored.sort { $0.score > $1.score }

        return Array(scored.prefix(limit))
    }

    // MARK: - Helpers

    /// Returns true when `date` falls within the half-open window [start, end).
    ///
    /// - `start == nil`: no lower bound.
    /// - `end == nil`: no upper bound.
    ///
    /// The lower bound is inclusive, so a drawer whose time equals `start` is
    /// inside. `Filter.createdAfter` is strict, so the two differ at that edge.
    /// The inclusive bound is kept because the caller may have computed `start`
    /// from a drawer's own capture time.
    private static func isInsideWindow(
        _ date: Date,
        start: Date?,
        end: Date?
    ) -> Bool {
        if let start, date < start { return false }
        if let end, date >= end { return false }
        return true
    }
}
