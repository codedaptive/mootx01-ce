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
    /// Confirmed-active, non-tombstoned tunnels whose source drawer is
    /// `drawerId`. The lifecycle filter runs at the SQL layer. Delegates to
    /// `Estate.activeTunnelsFrom(drawerId:)`.
    func activeTunnels(in handle: EstateHandle, from drawerId: String) async throws -> [Tunnel] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.activeTunnelsFrom(drawerId: drawerId)
    }

    /// Confirmed-active, non-tombstoned tunnels whose target drawer is
    /// `drawerId`. Delegates to `Estate.activeTunnelsTo(drawerId:)`.
    func activeTunnels(in handle: EstateHandle, to drawerId: String) async throws -> [Tunnel] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.activeTunnelsTo(drawerId: drawerId)
    }

    /// Active tunnels of any kind in `kinds` touching any drawer in
    /// `drawerIds` on the side `direction` names, in `filedAt` then id
    /// order, in one batched read; lifecycle, retirement and tombstone
    /// filters run at the SQL layer. Delegates to
    /// `Estate.activeTunnels(kinds:touching:direction:)`.
    func activeTunnels(
        in handle: EstateHandle,
        kinds: Set<TunnelKind>,
        touching drawerIds: [String],
        direction: TunnelReadDirection
    ) async throws -> [Tunnel] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.activeTunnels(kinds: kinds, touching: drawerIds, direction: direction)
    }
}
