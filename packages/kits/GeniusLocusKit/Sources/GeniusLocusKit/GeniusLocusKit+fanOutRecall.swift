import Foundation
import LocusKit

/// Cross-estate read fan-out on `GeniusLocusKit`.
///
/// Lattice-scoped fan-out is the kit's only cross-estate
/// behavior. Given a `LatticeRegion`, the kit routes a `RecallFrame`
/// to every open estate whose zoom window overlaps the region, then
/// aggregates the per-estate results. Estates whose windows are
/// disjoint from the region return nothing for that query — they are
/// not consulted, so no work is done in them.
///
/// This is not federation. Federation is a ConvergenceKit and ARIA_MCP
/// concern (spec invariant I-13: the substrate does not federate).
/// Cross-estate read fan-out here only routes local reads across
/// locally-opened estates and does not cross the device boundary.
public extension GeniusLocusKit {

    // MARK: - fanOutRecall

    /// Route a recall to every open estate whose zoom window overlaps
    /// `region`, then return the per-estate contributions.
    ///
    /// Routing semantics: an estate whose window is disjoint from the
    /// region is not consulted. An estate whose window overlaps the
    /// region runs the supplied `RecallFrame` through its existing
    /// `LocusKit.Estate.recall` surface (the same surface a caller
    /// would use through `estate(for:)`), and the resulting drawers
    /// are bundled into an `EstateRecallContribution` tagged with the
    /// originating handle.
    ///
    /// Pagination: the coordinator drains each estate's
    /// `RecallStream` fully before returning, so the caller receives
    /// the complete result set for each contributing estate. The
    /// `RecallFrame.limit` cap still applies per estate — it is a
    /// page size, not a global ceiling — which keeps the contract
    /// consistent with `Estate.recall`.
    ///
    /// Ordering: estates are visited serially in registry traversal
    /// order, which is unspecified. Callers that need a stable order
    /// across runs should sort the returned contributions by
    /// `handle.estateUUID` themselves.
    ///
    /// Clock: the call reads the clock once, at its start, and every
    /// contributing estate's recall runs at that one instant.
    ///
    /// - Parameters:
    ///   - frame: the recall to route. Every contributing estate
    ///     receives the same frame; per-estate variants are not offered.
    ///   - region: the lattice region the query is scoped to.
    /// - Returns: one contribution per contributing estate. Empty when
    ///   no open estate's window overlaps `region`.
    /// - Throws: `.invalidLatticeRegion` if the region is inverted.
    func fanOutRecall(
        _ frame: RecallFrame,
        region: LatticeRegion
    ) async throws -> [EstateRecallContribution] {
        let now = Date()
        let targets = try estatesOverlapping(region)
        var contributions: [EstateRecallContribution] = []
        contributions.reserveCapacity(targets.count)
        for handle in targets {
            guard let estate = registry[handle] else {
                // The registry was mutated mid-fan-out (a close raced
                // an in-flight fan-out). Skip the missing entry rather
                // than throw: the caller asked for "all currently
                // overlapping estates", and one of those has just
                // ceased to be currently open. Aggregate continues.
                continue
            }
            var drawers: [Drawer] = []
            let stream = await estate.recall(frame, now: now)
            for await page in stream {
                drawers.append(contentsOf: page.rows)
            }
            contributions.append(EstateRecallContribution(handle: handle, drawers: drawers))
        }
        return contributions
    }
}
