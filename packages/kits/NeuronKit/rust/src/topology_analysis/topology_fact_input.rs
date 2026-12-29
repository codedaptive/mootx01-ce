// topology_analysis/topology_fact_input.rs
//
// The `TopologyFactInput` struct.

/// One KGFact, reduced to the shared-subject bonding inputs.
#[derive(Clone, Debug, PartialEq)]
pub struct TopologyFactInput {
    pub subject: String,
    pub source_drawer_id: String,
}
