//! `in_process_manager`: a model runtime that loads in this process, through `InProcessFactory`.
use std::sync::{Arc, OnceLock};
use model_runtime_kit::{ModelRuntimeManager, RuntimeHostPolicy};

static IN_PROCESS_MANAGER: OnceLock<Arc<ModelRuntimeManager>> = OnceLock::new();

/// Dev-only, not product API: a process-wide manager over `InProcessFactory`,
/// built as `manager()` is. The live receipt tests load through it so the model
/// is resident in the test process the receipt sampler reads; it never reads
/// the mootai child. Process-wide: repeated calls return the same manager.
pub fn in_process_manager() -> Arc<ModelRuntimeManager> {
    Arc::clone(IN_PROCESS_MANAGER.get_or_init(|| Arc::new(ModelRuntimeManager::new(
        super::process_budget(), RuntimeHostPolicy::Worker, Arc::new(super::InProcessFactory), 60_000))))
}
