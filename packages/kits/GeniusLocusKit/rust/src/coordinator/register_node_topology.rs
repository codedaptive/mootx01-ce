//! `EstateCoordinator::register_node_topology`: Register a `NodeTopologyProvider` for the given
//! estate handle.

use super::*;

impl EstateCoordinator {
    /// Register a `NodeTopologyProvider` for the given estate handle.
    ///
    /// The provider gives the coordinator access to the host's parent-child
    /// node tree for the `NodeTreeNative` recall mode and for the structural
    /// lens path. When a provider is registered, `recall_tunnels` calls
    /// `provider.tree_edges(None)` EXACTLY ONCE at the start of each call
    /// (G1 — read-once-and-freeze), keeps the frozen edges whose child resolves
    /// to the queried wing (G5), and unions them as containment edges with
    /// the estate's stored tunnel edges before returning. The provider is never
    /// called again during that recall; determinism does not depend on provider
    /// stability after the freeze point.
    ///
    /// Topology boundary invariant (G4): the provider exposes exactly three
    /// methods (`parent_id` / `child_ids` / `tree_edges`) and NO content accessor.
    /// Any node-content need routes through CorpusKit. This seam will never be widened.
    ///
    /// G3 — sanctioned async/sync asymmetry: this port is synchronous.
    /// Conformance is proved by comparing edge output, not call shape.
    ///
    /// Re-registering replaces the existing entry for the handle (idempotent).
    /// When no provider is registered, `recall_tunnels` returns only stored tunnels.
    ///
    /// - Parameters:
    ///   - provider: The host-side topology adapter (`Arc<dyn NodeTopologyProvider>`).
    ///   - handle:   The estate to associate this topology with.
    pub fn register_node_topology(
        &mut self,
        handle: &EstateHandle,
        provider: Arc<dyn crate::node_topology::NodeTopologyProvider>,
    ) {
        self.node_topology_providers.insert(*handle, provider);
    }
}
