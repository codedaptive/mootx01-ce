// solver_bandit/default_for_solver_bandit.rs
//
// `Default` for `SolverBandit`.

use super::SolverBandit;

impl Default for SolverBandit {
    fn default() -> Self {
        Self::new()
    }
}
