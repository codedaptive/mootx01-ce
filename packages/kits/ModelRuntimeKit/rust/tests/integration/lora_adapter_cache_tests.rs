// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex, mpsc::channel};
use std::time::Duration;
use serde_json::json;
use uuid::Uuid;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager,
    RuntimeFailure, RuntimeHostPolicy, RuntimePriority, RuntimeReserveRequest, now_millis, lora_fixture::LoraFixture,
    LoraAdapterBoundRequest, LoraAdapterCache, LoraBaseManifest, LoraRefusal};
struct NoFactory;
impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}
struct Setup { root: tempfile::TempDir, manager: Arc<ModelRuntimeManager>, cache: LoraAdapterCache, locates: Arc<AtomicUsize> }
impl Setup {
    fn new(limit: i64) -> Self {
        let (root, fixture) = (tempfile::tempdir().unwrap(), LoraFixture::tiny());
        let manager = Arc::new(ModelRuntimeManager::new(limit, RuntimeHostPolicy::Worker, Arc::new(NoFactory), 3_600_000));
        let locates = Arc::new(AtomicUsize::new(0));
        let (packages, calls) = (root.path().to_path_buf(), Arc::clone(&locates));
        let cache = LoraAdapterCache::new(LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap(),
            Arc::clone(&manager), Box::new(move |id: &str| {
                calls.fetch_add(1, Ordering::SeqCst);
                Some(packages.join(id)).filter(|dir| dir.exists())
            }));
        fixture.write_adapter(&root.path().join("contact-v1"));
        Self { root, manager, cache, locates }
    }
    fn charged(&self) -> i64 { self.manager.status(now_millis()).reserved_bytes }
}
fn package_bytes(dir: &std::path::Path) -> i64 {
    ["adapter-manifest.json", "adapter.safetensors"].iter()
        .map(|name| std::fs::metadata(dir.join(name)).unwrap().len() as i64).sum()
}
fn request(adapter_id: &str) -> LoraAdapterBoundRequest {
    LoraAdapterBoundRequest { request_id: Uuid::from_u128(7), adapter_id: adapter_id.into(),
        rendered_input: b"text".to_vec(), maximum_output_tokens: 16, deadline_millis: 0 }
}
#[test]
fn first_use_loads_and_charges_and_later_uses_read_no_disk() {
    let setup = Setup::new(1_000_000);
    let package = setup.root.path().join("contact-v1");
    let bytes = package_bytes(&package);
    let first = setup.cache.adapter_for(&request("contact-v1")).unwrap();
    assert_eq!(first.adapter_id, "contact-v1");
    assert_eq!(setup.charged(), bytes);
    std::fs::remove_dir_all(&package).unwrap();
    let second = setup.cache.adapter_by_id("contact-v1").unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(setup.charged(), bytes);
}
#[test]
fn adapter_over_the_budget_is_refused_and_not_held() {
    let setup = Setup::new(1);
    let bytes = package_bytes(&setup.root.path().join("contact-v1"));
    setup.manager.set_memory_budget(bytes - 1).unwrap();
    assert_eq!(setup.cache.adapter_for(&request("contact-v1")).unwrap_err(),
        LoraRefusal::ResourceDenied { adapter: "contact-v1".into() });
    assert_eq!(setup.charged(), 0);
    setup.manager.set_memory_budget(bytes).unwrap();
    assert!(setup.cache.adapter_for(&request("contact-v1")).is_ok());
    assert_eq!(setup.charged(), bytes);
    assert_eq!(setup.manager.set_memory_budget(bytes - 1), Err(RuntimeFailure::ResourceDenied));
}
#[test]
fn release_drops_the_adapter_and_its_charge() {
    let setup = Setup::new(1);
    let package = setup.root.path().join("contact-v1");
    setup.manager.set_memory_budget(package_bytes(&package)).unwrap();
    let descriptor = super::descriptor_setup::descriptor();
    setup.manager.register(descriptor.clone()).unwrap();
    let reserve = || setup.manager.reserve(RuntimeReserveRequest { owner_id: "owner".into(),
        package_id: descriptor.package_id.clone(), priority: RuntimePriority::Foreground, request_bytes: 0,
        deadline_millis: now_millis() + 60_000 });
    let running = setup.cache.adapter_for(&request("contact-v1")).unwrap();
    setup.cache.release_adapter("unknown");
    assert_eq!(reserve().unwrap_err(), RuntimeFailure::ResourceDenied);
    setup.cache.release_adapter("contact-v1");
    assert!(reserve().is_ok());
    assert_eq!(setup.charged(), 1);
    assert_eq!(running.tensors, LoraFixture::expected_tensors([
        0x3C00, 0x4001, 0x3C02, 0x4003, 0x3C04, 0x4005, 0x3C06, 0x4007]));
    std::fs::remove_dir_all(&package).unwrap();
    assert_eq!(setup.cache.adapter_for(&request("contact-v1")).unwrap_err(),
        LoraRefusal::AdapterNotInstalled { adapter: "contact-v1".into() });
}
#[test]
fn refused_adapter_leaves_no_charge() {
    let setup = Setup::new(1_000_000);
    assert_eq!(setup.cache.adapter_by_id("").unwrap_err(), LoraRefusal::AdapterNotInstalled { adapter: "".into() });
    let mut other_base = LoraFixture::tiny();
    other_base.adapter["adapter_id"] = json!("other-base");
    other_base.adapter["base_checkpoint_sha256"] = json!("2".repeat(64));
    other_base.write_adapter(&setup.root.path().join("other-base"));
    LoraFixture::tiny().write_adapter(&setup.root.path().join("renamed"));
    let rows = [
        ("renamed", LoraRefusal::AdapterNotInstalled { adapter: "renamed".into() }),
        ("", LoraRefusal::NoAdapter { request_id: Uuid::from_u128(7) }),
        ("absent", LoraRefusal::AdapterNotInstalled { adapter: "absent".into() }),
        ("other-base", LoraRefusal::BaseChecksumMismatch { adapter: "other-base".into(),
            expected: "1".repeat(64), found: "2".repeat(64) }),
    ];
    for (id, expected) in rows {
        assert_eq!(setup.cache.adapter_for(&request(id)).unwrap_err(), expected);
        assert_eq!(setup.charged(), 0, "{id}");
    }
}
#[test]
fn a_loading_adapter_blocks_no_other_adapter() {
    let setup = Setup::new(1_000_000);
    let mut fixture = LoraFixture::tiny();
    for id in ["other", "slow"] {
        fixture.adapter["adapter_id"] = json!(id);
        fixture.write_adapter(&setup.root.path().join(id));
    }
    let ((entered_tx, entered), (release, released)) = (channel(), channel::<()>());
    let gate = Mutex::new((entered_tx, released));
    let packages = setup.root.path().to_path_buf();
    let cache = LoraAdapterCache::new(LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap(),
        Arc::clone(&setup.manager), Box::new(move |id: &str| {
            if id == "slow" {
                let gate = gate.lock().unwrap();
                gate.0.send(()).unwrap();
                gate.1.recv_timeout(Duration::from_secs(10)).expect("the other adapters were blocked");
            }
            Some(packages.join(id))
        }));
    cache.adapter_for(&request("contact-v1")).unwrap();
    std::thread::scope(|scope| {
        let slow = scope.spawn(|| cache.adapter_for(&request("slow")).map(|adapter| adapter.adapter_id.clone()));
        entered.recv().unwrap();
        for id in ["contact-v1", "other"] { assert_eq!(cache.adapter_by_id(id).unwrap().adapter_id, id); }
        release.send(()).unwrap();
        assert_eq!(slow.join().unwrap(), Ok("slow".to_string()));
    });
}
#[test]
fn concurrent_first_uses_load_and_charge_once() {
    let setup = Setup::new(1_000_000);
    let bytes = package_bytes(&setup.root.path().join("contact-v1"));
    let start = Barrier::new(4);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| { start.wait(); setup.cache.adapter_for(&request("contact-v1")).unwrap(); });
        }
    });
    assert_eq!(setup.locates.load(Ordering::SeqCst), 1);
    assert_eq!(setup.charged(), bytes);
}
