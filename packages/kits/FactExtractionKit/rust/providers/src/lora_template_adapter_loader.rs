use crate::template_adapter_load::template_adapter_load;
use fact_extraction_kit::{TemplateAdapterLoad, TemplateAdapterLoader};
use model_runtime_kit::LoraAdapterCache;
use std::sync::Arc;

pub struct LoraTemplateAdapterLoader {
    cache: Arc<LoraAdapterCache>,
}

impl LoraTemplateAdapterLoader {
    pub fn new(cache: Arc<LoraAdapterCache>) -> Self { Self { cache } }
}

impl TemplateAdapterLoader for LoraTemplateAdapterLoader {
    fn load(&self, adapter_id: &str) -> TemplateAdapterLoad {
        template_adapter_load(self.cache.adapter_by_id(adapter_id).as_ref().map(|_| ()))
    }
}
