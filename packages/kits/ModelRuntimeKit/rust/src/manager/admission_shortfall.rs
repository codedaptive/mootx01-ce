use crate::RuntimeFailure;
use super::{Inner, RuntimeReserveRequest, now_millis};

/// How many bytes `request` is over the budget (zero or less: it fits),
/// after its admission checks. The package's own charge counts unless it is
/// already loaded or leased; the sum saturates at `i64::MAX`.
pub(super) fn admission_shortfall(state:&Inner,request:&RuntimeReserveRequest)->Result<i64,RuntimeFailure> {
    let entry=state.registered.get(&request.package_id).ok_or(RuntimeFailure::UnsupportedPackage)?;
    if entry.paused || request.owner_id.is_empty() || request.request_bytes<0 { return Err(RuntimeFailure::UnsupportedPackage); }
    if state.unloading.contains(&request.package_id) { return Err(RuntimeFailure::ResourceDenied); }
    if request.deadline_millis<=now_millis() { return Err(RuntimeFailure::DeadlineExceeded); }
    let base=if state.loaded.contains_key(&request.package_id) || state.leases.values().any(|v|v.reservation.package_id==request.package_id) {
        0
    } else { entry.descriptor.estimated_peak_bytes };
    Ok(state.accounted_bytes().saturating_add(base).saturating_add(request.request_bytes).saturating_sub(state.limit_bytes))
}
