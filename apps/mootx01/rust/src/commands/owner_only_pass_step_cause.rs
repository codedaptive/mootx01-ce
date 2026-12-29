//! commands/owner_only_pass_step_cause.rs — the upgrade step cause for why the
//! owner-only pass stopped (S-568).

use super::owner_only_pass_error::OwnerOnlyPassError;
use super::upgrade::{StepCause, StepRefusal};

/// A target the pass could not read, check or restrict is the owner cause; a
/// target another account owns, a redirected file, or a file on a volume that
/// keeps no access lists, is the matching refusal.
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass maps its error"))]
pub(crate) fn owner_only_pass_step_cause(error: OwnerOnlyPassError) -> StepCause {
    match error {
        OwnerOnlyPassError::File(failure) => StepCause::owner_display(failure),
        OwnerOnlyPassError::NotOwnedByRunner { path } => StepCause::Refused(StepRefusal::NotOwnedByRunner { path }),
        OwnerOnlyPassError::Redirected { path } => StepCause::Refused(StepRefusal::Redirected { path }),
        OwnerOnlyPassError::VolumeKeepsNoAccessLists { path } =>
            StepCause::Refused(StepRefusal::VolumeKeepsNoAccessLists { path }),
    }
}

#[cfg(test)]
#[path = "owner_only_pass_step_cause_tests.rs"]
mod tests;
