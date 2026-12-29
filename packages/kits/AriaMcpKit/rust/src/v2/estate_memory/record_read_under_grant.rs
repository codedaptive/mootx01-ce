use crate::estate_registry::OpenEstate;
use crate::v2::core_memory::V2MemoryOperationContext;
use crate::v2::read_under_grant_audit::ReadUnderGrantCandidate;
use crate::v2::write_read_under_grant::write_read_under_grant;

/// Writes `candidate`'s sensitivity_read_under_grant row through
/// `write_read_under_grant`. The coordinator is locked for this one write
/// only. A poisoned lock or a failed write is an `Err`, which the caller
/// treats as a failed audit.
pub(super) fn record_read_under_grant(
    estate: &OpenEstate,
    context: &V2MemoryOperationContext,
    candidate: &ReadUnderGrantCandidate,
) -> Result<(), ()> {
    let mut coordinator = estate.coord.lock().map_err(drop)?;
    write_read_under_grant(&mut coordinator, &estate.handle, candidate, context.now_millis)
}
