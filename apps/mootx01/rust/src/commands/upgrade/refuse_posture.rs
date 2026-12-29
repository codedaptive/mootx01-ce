use genius_locus_kit::EstatePostureMismatch;

use super::{posture_refusal_line, StepCause, StepRefusal};

/// Print the command refusal and keep the mismatch for the step failure without retry advice.
pub(super) fn refuse_posture(mismatch: &EstatePostureMismatch) -> StepCause {
    println!("{}", posture_refusal_line(mismatch));
    StepCause::Refused(StepRefusal::PostureRefused(*mismatch))
}
