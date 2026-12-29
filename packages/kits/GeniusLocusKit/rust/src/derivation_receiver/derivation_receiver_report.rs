//! `DerivationReceiverReport`: one reconcile pass's counts.



#[derive(Clone, Debug, Default)]
pub struct DerivationReceiverReport {
    pub scanned: usize, pub accepted: usize, pub waiting: usize, pub stale: usize,
    pub refused: usize, pub invalid: usize, pub retained: usize,
    /// Work keys whose accepted result was gone and which accept a
    /// surviving result again.
    pub restored: usize,
}
