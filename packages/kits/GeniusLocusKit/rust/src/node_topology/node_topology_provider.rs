// node_topology/node_topology_provider.rs — the NodeTopologyProvider trait.

/// Host-side adapter giving GLK access to a strict parent-child node tree.
///
/// The substrate stores nothing about the host tree. Ids and shape are
/// host-owned; the substrate reads them once per recall start (G1) and
/// discards the snapshot when the recall completes.
///
/// Implementations must be `Send + Sync` so the coordinator can hold a
/// boxed reference across threaded call boundaries.
pub trait NodeTopologyProvider: Send + Sync {
    /// Return the parent node id of `node_id`, or `None` if `node_id` is
    /// a root (has no parent). The tree is strict — each node has at most
    /// one parent.
    ///
    /// Used only for non-recall topology queries. NOT called inside any
    /// deterministic recall path (G1).
    fn parent_id(&self, node_id: &str) -> Option<String>;

    /// Return the direct children of `node_id`. Returns an empty Vec when
    /// `node_id` is a leaf or is not present in the tree.
    ///
    /// Used only for non-recall topology queries. NOT called inside any
    /// deterministic recall path (G1).
    fn child_ids(&self, node_id: &str) -> Vec<String>;

    /// Return the INDUCED edge set for the given scope.
    ///
    /// An induced edge is a parent-child pair where BOTH endpoints are
    /// members of `scope`. When `scope` is `None`, the full forest is
    /// returned — every parent-child pair in the tree.
    ///
    /// This is the ONLY method the coordinator calls during a
    /// `NodeTreeNative` recall. It is called EXACTLY ONCE at recall start
    /// (G1) and the result is frozen into the StructureGraph for the duration
    /// of that recall. No subsequent call to `parent_id` or `child_ids`
    /// occurs inside any deterministic computation.
    ///
    /// Contract (LOCKED): a pair (parent, child) is included if and only if
    /// both parent and child are in `scope`. Implementations must honour this
    /// invariant.
    fn tree_edges(&self, scope: Option<&[String]>) -> Vec<(String, String)>;
}
