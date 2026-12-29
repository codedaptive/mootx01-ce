//! `EstateCoordinator::recall_tunnels`: Read the tunnels originating in `wing` for the estate
//! addressed by `handle`, unioned with any host-tree containment edges from a registered
//! `NodeTopologyProvider`.

use super::*;

impl EstateCoordinator {
    // MARK: - recall_tunnels

    /// Read the tunnels originating in `wing` for the estate addressed by
    /// `handle`, unioned with any host-tree containment edges from a registered
    /// `NodeTopologyProvider`.
    ///
    /// Resolves the handle through `estate_for_verb` and returns the
    /// non-tombstoned drawer-to-drawer tunnels whose source is `wing`,
    /// in stored filing order, followed by synthetic containment tunnels
    /// when a `NodeTopologyProvider` is registered for the handle.
    ///
    /// G1 — read-once-and-freeze: when a `NodeTopologyProvider` is registered
    /// for `handle`, `provider.tree_edges(None)` is called EXACTLY ONCE at the
    /// top of this method. The result is frozen into a local variable before the
    /// estate tunnel read begins. No subsequent provider call is made during this
    /// method or any downstream computation that consumes the returned `Vec`.
    ///
    /// G4 — topology boundary: the provider supplies ONLY edge topology
    /// (parent/child id pairs). No node content crosses this boundary.
    ///
    /// G5 — wing-scoped privacy: of the frozen edges, only those whose child
    /// is, by position in the estate's node tree, a room of `wing` or a chest
    /// under one become containment tunnels; root→wing edges never do, and a
    /// foreign wing's node ids never appear in this wing's result.
    ///
    /// When no provider is registered, returns only stored tunnels.
    pub fn recall_tunnels(
        &self,
        handle: &EstateHandle,
        wing: &str,
    ) -> Result<Vec<Tunnel>, VerbDispatchError> {
        self.recall_tunnels_with_ceiling(handle, wing, false)
    }
}
