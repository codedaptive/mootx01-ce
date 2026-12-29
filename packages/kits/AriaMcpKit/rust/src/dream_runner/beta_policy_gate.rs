//! `beta_policy_gate`: decide whether a due REM-BETA runs, from the dream
//! run's one policy read, as Swift's `runRemCycles` does
//! (DreamCommand+RemCycles.swift).

use neuron_kit::dreaming_cycle::DreamingPolicyLoadError;

/// Return the warning line that skips REM-BETA, or `None` when BETA runs.
///
/// - `None` (the run's policy read succeeded): `None`; BETA runs.
/// - `Some(error)` (the read failed and the run is on spec defaults): Swift's
///   line `mootx01 dream warning: REM-BETA policy restore failed: <error> — REM-BETA skipped`.
///   A returned line means BETA is skipped.
pub(super) fn beta_policy_gate(restore_failure: Option<&DreamingPolicyLoadError>) -> Option<String> {
    restore_failure
        .map(|e| format!("mootx01 dream warning: REM-BETA policy restore failed: {e} — REM-BETA skipped"))
}

#[cfg(test)]
#[path = "beta_policy_gate_tests.rs"]
mod tests;
