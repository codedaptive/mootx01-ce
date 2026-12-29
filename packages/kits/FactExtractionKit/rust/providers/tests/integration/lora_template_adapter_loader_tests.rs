use fact_extraction_kit::{TemplateAdapterLoad, TemplateAdapterLoader};
use fact_extraction_kit_providers::LoraTemplateAdapterLoader;
use model_runtime_kit::{lora_fixture::LoraFixture, LoraAdapterCache, LoraBaseManifest, ModelPackageDescriptor,
    ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, RuntimeFailure, RuntimeHostPolicy};
use std::sync::Arc;

struct NoFactory;
impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

#[test]
fn load_installed_adapter_and_refuse_wrong_base() {
    for (mismatch, located, expected) in [
        (false, true, TemplateAdapterLoad::Loaded),
        (false, false, TemplateAdapterLoad::NotInstalled),
        (true, true, TemplateAdapterLoad::Refused("adapter contact-v1 was trained on base 2222222222222222222222222222222222222222222222222222222222222222; the resident base is 1111111111111111111111111111111111111111111111111111111111111111".into())),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut fixture = LoraFixture::tiny();
        fixture.write_base(&root.path().join("base"));
        if mismatch { fixture.adapter["base_checkpoint_sha256"] = serde_json::json!("2222222222222222222222222222222222222222222222222222222222222222"); }
        let adapter = root.path().join("adapter");
        fixture.write_adapter(&adapter);
        LoraFixture::write_install_record(&adapter, &["adapter-manifest.json", "adapter.safetensors"]);
        let base = LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap();
        let manager = Arc::new(ModelRuntimeManager::new(1_000_000, RuntimeHostPolicy::Worker, Arc::new(NoFactory), 3_600_000));
        let cache = Arc::new(LoraAdapterCache::new(base, manager, Box::new(move |_| located.then(|| adapter.clone()))));
        let loader = LoraTemplateAdapterLoader::new(cache);
        assert_eq!(loader.load("contact-v1"), expected);
    }
}
