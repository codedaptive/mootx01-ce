use super::*;

#[derive(Debug)]
pub(super) enum ReexecOutcome { Converged, Unlaunchable(StepCause), ChildFailed(std::process::ExitStatus) }
