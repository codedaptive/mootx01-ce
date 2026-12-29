use corpus_kit_providers::RuntimeModelAccountingContext;
use model_runtime_kit::ExternalRuntimeAllocation;

pub(crate) fn context() -> RuntimeModelAccountingContext {
    let manager = crate::process_model_runtime::manager();
    let releasing = manager.clone();
    RuntimeModelAccountingContext::new("product", move |estimate| {
        manager.register_external_allocation(ExternalRuntimeAllocation {
            id: estimate.id, owner_id: estimate.owner_id,
            estimated_peak_bytes: estimate.estimated_peak_bytes,
            observed_resident_bytes: None, observed_worker_bytes: None,
            sampled_at_millis: None, worker_included: false,
        }).map_err(|error| format!("{error:?}"))
    }, move |id| releasing.release_external_allocation(&id))
}
