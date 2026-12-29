use super::*;

#[derive(Debug)]
pub(super) enum UpgradeFailure { EstateStep { step: EstateStep, cause: StepCause } }

impl std::fmt::Display for UpgradeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::EstateStep { step, cause } = self;
        write!(f, "upgrade estate step {} failed: {cause}", step.id())?;
        // The rerun advice only where a rerun can clear the failure (see
        // `StepCause::rerun_can_clear`); each refusal it excludes carries its own text.
        if cause.rerun_can_clear() { f.write_str(". Run `mootx01 upgrade` to retry.") } else { Ok(()) }
    }
}
