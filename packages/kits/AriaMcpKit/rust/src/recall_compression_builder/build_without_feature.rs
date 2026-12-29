//! `build` when native recall compression is not compiled in: an enabled
//! request stays visible as an unavailable scorer.
use context_distill_lib::learned_evidence_compression::TokenScorer;
use super::select_config::select_config;
use super::unavailable::unavailable;

pub fn build(directory:&std::path::Path)->Option<std::sync::Arc<dyn TokenScorer>> {
    let raw=std::fs::read(directory.join("config.json")).ok()?;
    let root:serde_json::Value=serde_json::from_slice(&raw).ok()?;
    let config=root.get("recall_compression")?;
    if config.get("enabled")?.as_bool()!=Some(true) {return None;}
    match select_config(config,crate::process_model_runtime::physical_memory_bytes(),cfg!(target_os="ios")) {
        Ok(None) => None,
        Ok(Some(_)) => Some(unavailable("native recall compression is not compiled into this binary")),
        Err(reason) => Some(unavailable(reason)),
    }
}
