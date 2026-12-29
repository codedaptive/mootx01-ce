use std::sync::Arc;
use super::{lora_zero_adapter, LoraAdapter, LoraAdapterBoundRequest, LoraAdapterCache,
    LoraBaseManifest, LoraRefusal, ResidentAdapterChoice};

pub fn resolve_resident_adapter(
    choice: ResidentAdapterChoice,
    request: &LoraAdapterBoundRequest,
    base: &LoraBaseManifest,
    cache: &LoraAdapterCache,
) -> Result<Arc<LoraAdapter>, LoraRefusal> {
    match select(choice, base) {
        Some(adapter) => Ok(Arc::new(adapter)),
        None => cache.adapter_for(request),
    }
}

fn select(choice: ResidentAdapterChoice, base: &LoraBaseManifest) -> Option<LoraAdapter> {
    match choice {
        ResidentAdapterChoice::Zero => Some(lora_zero_adapter(base)),
        ResidentAdapterChoice::Named => None,
    }
}
