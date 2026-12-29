//! commands/converge_debt_recording.rs — what an upgrade convergence step
//! still owes, by step name. A step records its debt before it starts work and
//! clears it when done, so a step killed part-way is resumed by the next
//! `mootx01 upgrade`. `ConvergeDebtLedger` is the durable store; tests pass a
//! recording fake. The Swift port's `ConvergeDebtRecording` is the same contract.

use std::collections::BTreeSet;

/// The debt store an upgrade convergence step records its owed work in.
pub trait ConvergeDebtRecording {
    /// The items `step` still owes; empty when it owes nothing.
    fn owed(&self, step: &str) -> Result<BTreeSet<String>, String>;
    /// Replace what `step` owes with `owes`, keeping every other step's debt.
    fn record(&self, step: &str, owes: &BTreeSet<String>) -> Result<(), String>;
    /// Forget `step`'s debt.
    fn clear(&self, step: &str) -> Result<(), String>;
}
