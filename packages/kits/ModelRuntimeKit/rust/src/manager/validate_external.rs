use crate::RuntimeFailure;
use super::ExternalRuntimeAllocation;

pub(super) fn validate_external(value:&ExternalRuntimeAllocation)->Result<(),RuntimeFailure> {
    if value.id.is_empty() || value.owner_id.is_empty() || value.estimated_peak_bytes<=0
        || value.observed_resident_bytes.is_some_and(|v|v<0)
        || value.observed_worker_bytes.is_some_and(|v|v<0)
        || value.sampled_at_millis.is_some()
            != (value.observed_resident_bytes.is_some() || value.observed_worker_bytes.is_some())
        || (value.worker_included && value.observed_worker_bytes.is_none()) {
        return Err(RuntimeFailure::UnsupportedPackage);
    } Ok(())
}
