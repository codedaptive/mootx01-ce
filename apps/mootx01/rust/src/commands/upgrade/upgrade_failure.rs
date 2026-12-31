use super::*;

#[derive(Debug)]
pub(super) enum UpgradeFailure {
    StatsStore,
    EstateStep { step: EstateStep, cause: StepCause },
}

impl std::fmt::Display for UpgradeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::EstateStep { step, cause } = self else { return Ok(()) };
        write!(f, "upgrade estate step {} failed: {cause}", step.id())?;
        if cause.rerun_can_clear() { f.write_str(". Run `mootx01 upgrade` to retry.") } else { Ok(()) }
    }
}
