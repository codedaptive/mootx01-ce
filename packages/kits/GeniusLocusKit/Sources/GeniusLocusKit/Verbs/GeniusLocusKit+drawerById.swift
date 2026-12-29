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
    /// The single drawer with this storage row id, or nil when the estate has
    /// no such row. Tombstoned rows are returned like any other; a caller that
    /// wants believed rows only filters on the result. Delegates to
    /// `Estate.drawerById(rowID:)`.
    func drawerById(in handle: EstateHandle, rowID: String) async throws -> Drawer? {
        let estate = try estate(for: handle)
        return try await estate.drawerById(rowID: rowID)
    }
}
