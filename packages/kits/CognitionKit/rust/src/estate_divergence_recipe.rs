//! EstateDivergence: the result `crate::try_run_estate_divergence` returns when
//! it compares two estates' room distributions by Jensen-Shannon / KL
//! divergence (NeuronKit `drift`). Low means organized alike; high means they
//! diverge.
//!
//! This is not `mind_overlap_recipe` (Lens 9). MindOverlap fingerprints each
//! estate's drawers under a shared hyperplane family and compares DP summaries;
//! estate divergence reads both estates' room distributions directly, is
//! non-private and same-device, so it is not the federated lens.

use neuron_kit::DriftScore;

/// How two estates' mental models compare. Low `divergence` = convergent.
#[derive(Debug, Clone, PartialEq)]
pub struct EstateDivergence {
    pub divergence: DriftScore,
    pub a_count: usize,
    pub b_count: usize,
}
