import Foundation
import SubstrateML
import SubstrateTypes

public extension GeniusLocusKit {

    /// Returns the IDs of drawers whose `eventTime` falls within `window`.
    ///
    /// Uses `.structured` hydration — only metadata columns are read from storage;
    /// the `content` blob is never fetched. This is an O(N_estate) metadata scan,
    /// not an O(N_estate × blob_size) content scan.
    ///
    /// The returned set is lowercased UUID strings, matching the format expected by
    /// `glkEventLagPairs(in:window:allowedRowIDs:)`. Callers pass this set as the
    /// `allowedRowIDs` argument to gate the audit-entry fold to only the drawers
    /// whose semantic event time falls within the requested window.
    ///
    /// `eventTime` is always populated (backfilled from `filedAt` for legacy rows),
    /// so there is no nil case.
    ///
    /// - Parameters:
    ///   - handle: Open estate handle.
    ///   - window: Closed date range; drawers whose `eventTime` falls within are
    ///     included in the returned set.
    /// - Returns: Lowercased UUID strings for all matching drawers.
    /// - Throws: `.estateNotOpen` if the handle is not in the registry.
    func glkDrawerIDsForEventTimeWindow(
        in handle: EstateHandle,
        window: ClosedRange<Date>
    ) async throws -> Set<String> {
        let estate = try estate(for: handle)
        // .structured hydration: fetches id, eventTime, and all other metadata
        // columns, but projects away the content blob. This avoids the
        // O(N_estate × blob_size) full-corpus hydration, a denial-of-service
        // exposure on large estates.
        let drawers = try await estate.allDrawers(hydrationLevel: .structured, limit: nil)
        return Set(
            drawers
                .filter { window.contains($0.eventTime) }
                .map { $0.id.lowercased() }
        )
    }
}
