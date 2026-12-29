// topology_analysis/kgfact_clique_cap.rs
//
// The `KGFACT_CLIQUE_CAP` constant.

/// Maximum number of drawers per KGFact subject group bonded into the
/// shared-subject clique. A subject shared by many drawers
/// (generic label or data-quality issue) generates O(n²) adjacency edges;
/// capping at KGFACT_CLIQUE_CAP limits one group to at most
/// KGFACT_CLIQUE_CAP*(KGFACT_CLIQUE_CAP-1)/2 = 1 225 edges. Drawers beyond
/// the cap are excluded from bonding for that subject — they still appear in
/// the graph as isolated or tunnel-bonded nodes. Cap hit is printed once per
/// group (no subject content — avoids logging user data).
pub const KGFACT_CLIQUE_CAP: usize = 50;
