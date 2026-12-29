use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use crate::ModelRuntimeManager;
use super::{LoraAdapter, LoraAdapterBoundRequest, LoraBaseManifest, LoraRefusal, load_lora_adapter};

type Locate = Box<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;
type Slot = Arc<Mutex<Option<Arc<LoraAdapter>>>>;

pub struct LoraAdapterCache {
    base: LoraBaseManifest,
    manager: Arc<ModelRuntimeManager>,
    locate: Locate,
    slots: Mutex<BTreeMap<String, Slot>>,
}

impl LoraAdapterCache {
    pub fn new(base: LoraBaseManifest, manager: Arc<ModelRuntimeManager>, locate: Locate) -> Self {
        Self { base, manager, locate, slots: Mutex::new(BTreeMap::new()) }
    }

    pub fn adapter_for(&self, request: &LoraAdapterBoundRequest) -> Result<Arc<LoraAdapter>, LoraRefusal> {
        let id = &request.adapter_id;
        if id.is_empty() { return Err(LoraRefusal::NoAdapter { request_id: request.request_id }); }
        self.adapter_by_id(id)
    }

    pub fn adapter_by_id(&self, id: &str) -> Result<Arc<LoraAdapter>, LoraRefusal> {
        let not_installed = || LoraRefusal::AdapterNotInstalled { adapter: id.into() };
        if id.is_empty() { return Err(not_installed()); }
        let slot = self.slot(id);
        let mut held = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(adapter) = &*held { return Ok(Arc::clone(adapter)); }
        let dir = (self.locate)(id).ok_or_else(not_installed)?;
        let adapter = Arc::new(load_lora_adapter(&dir, &self.base)?);
        if adapter.adapter_id != id { return Err(not_installed()); }
        self.manager.charge_adapter(id, adapter.installed_bytes)
            .map_err(|_| LoraRefusal::ResourceDenied { adapter: id.into() })?;
        *held = Some(Arc::clone(&adapter));
        Ok(adapter)
    }

    pub fn release_adapter(&self, adapter_id: &str) {
        let slot = self.slot(adapter_id);
        let mut held = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if held.take().is_some() { self.manager.release_adapter_charge(adapter_id); }
    }

    fn slot(&self, adapter_id: &str) -> Slot {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(slots.entry(adapter_id.into()).or_default())
    }
}
