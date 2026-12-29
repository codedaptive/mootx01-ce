use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;
use crate::{ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory,
    ModelRuntimeManager, RuntimeFailure, RuntimeHostPolicy};
use super::{lora_fixture::LoraFixture, resolve_resident_adapter, LoraAdapterBoundRequest,
    LoraAdapterCache, LoraBaseManifest, LoraRefusal, ResidentAdapterChoice::{Named, Zero}};

struct NoFactory;

impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

#[test]
fn zero_bypasses_lookup_and_named_preserves_refusals() {
    let base = LoraBaseManifest::from_slice(LoraFixture::tiny().base.to_string().as_bytes()).unwrap();
    let manager = Arc::new(ModelRuntimeManager::new(
        i64::MAX, RuntimeHostPolicy::Worker, Arc::new(NoFactory), 3_600_000,
    ));
    let request_id = Uuid::from_u128(7);
    for (choice, id, refusal, expected_calls) in [
        (Zero, "absent", None, 0),
        (Zero, "", None, 0),
        (Named, "absent", Some(LoraRefusal::AdapterNotInstalled { adapter: "absent".into() }), 1),
        (Named, "", Some(LoraRefusal::NoAdapter { request_id }), 0),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let cache = LoraAdapterCache::new(base.clone(), Arc::clone(&manager), Box::new(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            None
        }));
        let request = LoraAdapterBoundRequest {
            request_id, adapter_id: id.into(), rendered_input: Vec::new(),
            maximum_output_tokens: 1, deadline_millis: i64::MAX,
        };
        let result = resolve_resident_adapter(choice, &request, &base, &cache);
        assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{choice:?} {id:?}");
        if let Some(error) = refusal {
            assert_eq!(result.unwrap_err(), error, "{choice:?} {id:?}");
            continue;
        }
        let adapter = result.unwrap();
        assert_eq!(adapter.adapter_id, "zero");
        assert_eq!(adapter.rank, 0);
        assert_eq!(adapter.installed_bytes, 0);
        assert_eq!(adapter.tensors.len(), base.adapter_inputs.len());
        for (tensor, input) in adapter.tensors.iter().zip(&base.adapter_inputs) {
            assert_eq!(tensor.name, input.name);
            assert_eq!(tensor.shape, input.shape);
            assert_eq!(tensor.bits, vec![0; input.shape.iter().product()]);
        }
    }
}
