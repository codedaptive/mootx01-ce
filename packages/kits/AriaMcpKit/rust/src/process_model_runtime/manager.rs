use std::sync::{Arc,OnceLock};
use model_runtime_kit::{ModelRuntimeManager,RuntimeHostPolicy};
use super::process_budget;
use super::child_routed_factory::ChildRoutedFactory;

static MANAGER:OnceLock<Arc<ModelRuntimeManager>>=OnceLock::new();

/// The process's model runtime. Its factory routes every package through
/// `route_load`: to the mootai child when one is installed. With no child the
/// Tiny and a package a kit's registration matches fail with
/// `UnavailableBackend` (a judge the activation did not validate,
/// `UnsupportedPackage`); any other package goes to the in-process factory,
/// which refuses with `UnsupportedPackage` what it does not serve.
pub fn manager()->Arc<ModelRuntimeManager> {
    // `RuntimeHostPolicy::Worker` is a label only. The manager stores it and copies
    // it into each session's `host`; no routing decision reads it.
    Arc::clone(MANAGER.get_or_init(||Arc::new(ModelRuntimeManager::new(
        process_budget(),RuntimeHostPolicy::Worker,Arc::new(ChildRoutedFactory),60_000))))
}
