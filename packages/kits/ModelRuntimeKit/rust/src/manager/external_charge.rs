use super::ExternalRuntimeAllocation;

pub(super) fn external_charge(value:&ExternalRuntimeAllocation)->i64 {
    value.estimated_peak_bytes.max(value.observed_resident_bytes.unwrap_or(0).saturating_add(
        if value.worker_included {0}else{value.observed_worker_bytes.unwrap_or(0)}))
}
