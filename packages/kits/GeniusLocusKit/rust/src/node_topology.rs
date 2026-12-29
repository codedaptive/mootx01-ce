// node_topology.rs — GeniusLocusKit NodeTopologyProvider.
//
// G3 — sanctioned async/sync asymmetry: the trait is synchronous because the
// crate uses no async runtime. Conformance is proved by comparing EDGE OUTPUT
// against a canonical fixed-edge test-double provider — the call shape
// difference does not affect the result. This mirrors the NeuronKit
// policy-store precedent.
//
// G4 — topology boundary invariant: this trait declares EXACTLY three
// methods (parent_id / child_ids / tree_edges) and NO content accessor.
// Any node-content need routes through CorpusKit. This seam will never
// be widened (SPEC invariant I-G4).

mod memory_topology_provider;
mod node_topology_provider;

pub use memory_topology_provider::MemoryTopologyProvider;
pub use node_topology_provider::NodeTopologyProvider;
