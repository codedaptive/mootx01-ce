use super::*;

/// Only a launch failure permits the current image to attempt convergence.
/// A launched child owns its outcome; retrying its failure in an older image
/// could mask a refused conversion and wrongly enable the service restart.
pub(super) fn after_reexec(outcome: ReexecOutcome, fallback: impl FnOnce() -> UpgradeResult) -> UpgradeResult {
    match outcome {
        ReexecOutcome::Converged => Ok(()),
        ReexecOutcome::Unlaunchable(cause) => {
            println!("Note: converging with the previous binary — the installed one could not run ({cause}).");
            fallback()
        }
        ReexecOutcome::ChildFailed(status) => Err(UpgradeFailure::EstateStep {
            step: EstateStep::ChildConvergence, cause: StepCause::owner_display(status),
        }),
    }
}
