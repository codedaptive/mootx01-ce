// branch_score.rs — BranchScore, advisory ranking metadata for a branch.

/// Advisory scoring metadata for a branch (Brain-layer ranking input);
/// The substrate does not derive these.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BranchScore {
    pub quality: f64,
    pub new_drawer_count: usize,
}
