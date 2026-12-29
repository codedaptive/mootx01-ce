
import Foundation
import LocusKit
import SynapseKit
import CorpusKit

extension ProximityScanCore {
    /// Ladder cut: a per-probe neighbour list whose truncation NEVER lands
    /// inside a distance tie group, so the pair set is identical across estate
    /// provisionings even when candidates carry byte-identical vectors (a
    /// distance+vecHash tie falls to the per-run random UUID — the ordering is
    /// per-run stable but not cross-run stable).
    ///
    /// Rungs, with `units` = the caller's neighbour budget:
    ///   1. Fetch units×3; cut at the FIRST distance boundary at or after
    ///      `units` (keep everything above the cut).
    ///   2. No boundary there → fetch units×6; look again.
    ///   3. Still none → cut at the LAST distance boundary INSIDE `units`
    ///      (the longest determinate prefix, shorter than the budget).
    ///   4. No boundary anywhere (the whole pool is one tie group) → return
    ///      NOTHING and flag non-unique; the caller surfaces the count. Zero
    ///      pairs beats a run-dependent subset.
    /// A pool the store exhausts (fewer rows than requested) is complete —
    /// nothing was cut, so it is returned whole. Every rung is deterministic
    /// because the underlying order is (distance, vecHash, key) and cuts land
    /// only on distance boundaries.
    /// `fetch` runs the lane's `findNearest` at the given limit — a closure
    /// so this file never spells the ambiguous `Engram` name.
    static func ladderNeighbours(
        units: Int,
        fetch: (Int) async throws -> [VectorMatch]
    ) async -> (matches: [VectorMatch], nonUnique: Bool) {
        // Rung 1 (units×3), rung 2 (units×6).
        for factor in [3, 6] {
            let limit = units * factor
            guard let matches = try? await fetch(limit) else {
                return ([], false)
            }
            // Exhausted pool: the store returned everything it has — the
            // result is complete, no cut happened, nothing to disambiguate.
            if matches.count < limit { return (matches, false) }
            // First distance boundary at or after `units`.
            for i in units..<matches.count
            where matches[i].distance != matches[i - 1].distance {
                return (Array(matches[..<i]), false)
            }
            // No boundary in this rung's pool — climb (or fall through to
            // rung 3 after the ×6 attempt).
            if factor == 6 {
                // Rung 3: the longest determinate prefix INSIDE `units`.
                for i in stride(from: units - 1, through: 1, by: -1)
                where matches[i].distance != matches[i - 1].distance {
                    return (Array(matches[..<i]), false)
                }
                // Rung 4: one giant tie group — non-unique neighbourhood.
                return ([], true)
            }
        }
        // Unreachable: the loop always returns on factor == 6.
        return ([], true)
    }
}
