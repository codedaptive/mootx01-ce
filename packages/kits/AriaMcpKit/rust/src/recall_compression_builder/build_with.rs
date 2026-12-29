//! `build_with`: the native LLMLingua scorer over a given model runtime.
use std::{path::Path, sync::Arc};
use context_distill_lib::learned_evidence_compression::TokenScorer;
use model_runtime_kit::ModelRuntimeManager;
use model_runtime_kit_providers::LLMLinguaRuntimeTokenScorer;
use super::configured::configured;
use super::select_config::select_config;
use super::unavailable::unavailable;

/// `build` loading through the runtime `manager` returns; it is called only
/// once the settings select a profile and its descriptor is valid.
pub(crate) fn build_with(directory: &Path, manager: impl FnOnce() -> Arc<ModelRuntimeManager>)
    -> Option<Arc<dyn TokenScorer>> {
    let raw = std::fs::read(directory.join("config.json")).ok()?;
    let root: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let config = root.get("recall_compression")?;
    if config.get("enabled")?.as_bool() != Some(true) { return None; }
    let selected = match select_config(config, crate::process_model_runtime::physical_memory_bytes(), cfg!(target_os="ios")) {
        Ok(Some(selected)) => selected,
        Ok(None) => return None,
        Err(reason) => return Some(unavailable(reason)),
    };
    match configured(&selected) {
        Ok((descriptor, tokenizer, budget)) => {
            match LLMLinguaRuntimeTokenScorer::new_with_budget(
                manager(), descriptor, &tokenizer, &budget, uuid::Uuid::new_v4().to_string()) {
                Ok(scorer) => Some(Arc::new(scorer)),
                Err(error) => {
                    eprintln!("recall compression unavailable: invalid tokenizer package ({error:?}); deterministic fallback remains available");
                    Some(unavailable(format!("invalid tokenizer package: {error:?}")))
                }
            }
        }
        Err(reason) => {
            eprintln!("recall compression unavailable: {reason}; deterministic fallback remains available");
            Some(unavailable(reason))
        }
    }
}
