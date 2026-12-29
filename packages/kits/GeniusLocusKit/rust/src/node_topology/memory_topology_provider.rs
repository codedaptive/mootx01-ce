// node_topology/memory_topology_provider.rs — MemoryTopologyProvider, the
// in-memory test double of NodeTopologyProvider.

use super::NodeTopologyProvider;

/// In-memory test-double implementation of `NodeTopologyProvider`.
///
/// Holds an explicit parent-map (`node → parent`). Suitable for canonical
/// conformance tests (G2): fixed deterministic edges allow byte-identical
/// output comparison.
pub struct MemoryTopologyProvider {
    /// Map from each node id to its parent id. Nodes with no entry are roots.
    parent_map: std::collections::HashMap<String, String>,
}

impl MemoryTopologyProvider {
    /// Construct a provider from a list of (child, parent) pairs.
    ///
    /// Each pair `(child, parent)` asserts that `parent` is the direct
    /// parent of `child`. Roots are absent from the list (no parent entry).
    pub fn new(edges: impl IntoIterator<Item = (String, String)>) -> Self {
        let parent_map: std::collections::HashMap<String, String> =
            edges.into_iter().collect();
        Self { parent_map }
    }
}

impl NodeTopologyProvider for MemoryTopologyProvider {
    fn parent_id(&self, node_id: &str) -> Option<String> {
        self.parent_map.get(node_id).cloned()
    }

    fn child_ids(&self, node_id: &str) -> Vec<String> {
        self.parent_map
            .iter()
            .filter_map(|(child, parent)| {
                if parent == node_id {
                    Some(child.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    fn tree_edges(&self, scope: Option<&[String]>) -> Vec<(String, String)> {
        match scope {
            None => {
                // Full forest: every parent-child pair in the tree.
                self.parent_map
                    .iter()
                    .map(|(child, parent)| (parent.clone(), child.clone()))
                    .collect()
            }
            Some(scope_ids) => {
                // Induced edge set: both endpoints must be in scope.
                let scope_set: std::collections::HashSet<&str> =
                    scope_ids.iter().map(|s| s.as_str()).collect();
                self.parent_map
                    .iter()
                    .filter_map(|(child, parent)| {
                        if scope_set.contains(child.as_str())
                            && scope_set.contains(parent.as_str())
                        {
                            Some((parent.clone(), child.clone()))
                        } else {
                            None
                        }
                    })
                    .collect()
            }
        }
    }
}
