//! `EstateCoordinator::INITIAL_INFERENCE_BUDGET`: Initial inference budget assigned to every
//! newly-issued grant.
//! `EstateCoordinator::BUDGET_DEBIT_PER_READ`: Per-read budget debit quantum (0.01 per read, ~100
//! reads on a fresh 1.0 budget).

use super::*;

impl EstateCoordinator {
    /// Initial inference budget assigned to every newly-issued grant.
    ///
    /// Every grant leaves `issue_grant` with `inference_remaining_budget ==
    /// INITIAL_INFERENCE_BUDGET`. The canonical signing payload always uses
    /// this value at signature-verification time (step 4.5 of
    /// `federated_recall`), regardless of how much budget has been debited
    /// since issue — because the granter signed with the initial budget, not
    /// the current debited value.
    pub const INITIAL_INFERENCE_BUDGET: f64 = 1.0;

    /// Per-read budget debit quantum (0.01 per read, ~100 reads on
    /// a fresh 1.0 budget). Spec §6 is silent on debit amount; fail-closed
    /// chosen rule: 0.01 per read. A grant whose budget falls to or below
    /// 0.0 refuses all further reads.
    pub const BUDGET_DEBIT_PER_READ: f64 = 0.01;
}
