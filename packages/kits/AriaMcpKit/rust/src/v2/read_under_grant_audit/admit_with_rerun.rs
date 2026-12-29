use std::collections::BTreeSet;

use uuid::Uuid;

use super::audit_state::AuditState;
use super::{ReadUnderGrantAdmission, ReadUnderGrantCandidate, MAXIMUM_RERUNS};

/// `admit`, then while a round yields a new failure and fewer than
/// `MAXIMUM_RERUNS` reruns have run: `rerun` with every failed id so far, and
/// audit the restricted candidates of its result not audited before. An id
/// that passed is never audited again; an id that failed is never audited
/// again and never served. A rerun that fails ends the reruns, and the last
/// result `rerun` returned (or `initial`) is served; its error is not passed
/// on, since it could show that a protected drawer matched; one rerun-failed
/// line follows the failure lines. The last result is served with every
/// restricted or secret candidate that did not pass removed.
pub fn admit_with_rerun<E, R>(
    initial: Vec<ReadUnderGrantCandidate>,
    estate: Uuid,
    grant: Option<Uuid>,
    mut audit: impl FnMut(&ReadUnderGrantCandidate) -> Result<(), E>,
    mut rerun: impl FnMut(&BTreeSet<String>) -> Result<Vec<ReadUnderGrantCandidate>, R>,
) -> ReadUnderGrantAdmission {
    let mut state = AuditState::default();
    let mut candidates = initial;
    let mut new_failure = state.round(&candidates, estate, grant, &mut audit);
    let mut reruns = 0;
    while new_failure && reruns < MAXIMUM_RERUNS {
        match rerun(&state.failed) {
            Ok(next) => candidates = next,
            Err(_) => {
                state.rerun_failed(estate, grant);
                break;
            }
        }
        reruns += 1;
        new_failure = state.round(&candidates, estate, grant, &mut audit);
    }
    state.finish(candidates)
}
