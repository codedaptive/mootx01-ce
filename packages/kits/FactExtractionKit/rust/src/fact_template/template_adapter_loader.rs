use super::TemplateAdapterLoad;

pub trait TemplateAdapterLoader: Send + Sync {
    fn load(&self, adapter_id: &str) -> TemplateAdapterLoad;
}
