//! The one writer of `sensitivity_read_under_grant` audit rows in this kit.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use uuid::Uuid;

use super::read_under_grant_audit::ReadUnderGrantCandidate;

/// Writes `candidate`'s sensitivity_read_under_grant row through the
/// coordinator the caller already holds. A drawer id that is not a UUID is an
/// `Err` before GeniusLocusKit is called, since its writer records nothing for
/// such an id and reports success; a writer error is an `Err` too. The caller
/// treats either as a failed audit.
pub fn write_read_under_grant(
    coordinator: &mut EstateCoordinator,
    handle: &EstateHandle,
    candidate: &ReadUnderGrantCandidate,
    now_millis: i64,
) -> Result<(), ()> {
    Uuid::parse_str(&candidate.id).map_err(drop)?;
    coordinator
        .record_sensitivity_read_under_grant(handle, candidate.sensitivity, &candidate.id, now_millis)
        .map_err(drop)
}
