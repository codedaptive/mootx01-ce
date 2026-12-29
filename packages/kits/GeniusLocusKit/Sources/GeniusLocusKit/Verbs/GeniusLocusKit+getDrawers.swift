import Foundation
import LocusKit
import SubstrateTypes

/// Handle-scoped estate reads for access surfaces.
///
/// ARIA and the other consumers above GeniusLocusKit address an estate by
/// `EstateHandle` and never hold the `LocusKit.Estate` behind it: GLK resolves
/// the handle, delegates to the one `Estate` method the read needs, and returns
/// the result (the B-1 pattern `recallTunnels` and the dreaming reads follow).
/// Each method here mirrors an `Estate` method by name and argument labels,
/// with the handle as the leading `in:` argument: `kit.getDrawers(in: handle,
/// ids:hydrationLevel:)` wraps `Estate.getDrawers(ids:hydrationLevel:)`.
///
/// Every method throws `GeniusLocusKitError.estateNotOpen` for a stale handle.
public extension GeniusLocusKit {
    /// The drawers whose storage ids are in `ids`, at the given hydration
    /// level, with no frame applied. Callers that need the sensitivity gate
    /// use `getDrawers(in:ids:matchingFrame:hydrationLevel:)` instead.
    /// Delegates to `Estate.getDrawers(ids:hydrationLevel:)`.
    func getDrawers(
        in handle: EstateHandle,
        ids: [String],
        hydrationLevel: HydrationLevel
    ) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        return try await estate.getDrawers(ids: ids, hydrationLevel: hydrationLevel)
    }

    /// The drawers whose storage ids are in `ids`, split into the rows the
    /// frame admits and the rows it withholds. Delegates to
    /// `Estate.getDrawers(ids:matchingFrame:hydrationLevel:)`.
    func getDrawers(
        in handle: EstateHandle,
        ids: [String],
        matchingFrame frame: RecallFrame,
        hydrationLevel: HydrationLevel
    ) async throws -> FrameFilteredDrawers {
        let estate = try estate(for: handle)
        return try await estate.getDrawers(
            ids: ids,
            matchingFrame: frame,
            hydrationLevel: hydrationLevel)
    }
}
