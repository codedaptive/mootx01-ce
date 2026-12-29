// codechi:test zit
use model_runtime_kit::*;
use std::sync::Arc;
struct NoLoad;
impl ModelRuntimeBackendFactory for NoLoad {
    fn load(&self,_:&ModelPackageDescriptor)->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {Err(RuntimeFailure::UnavailableBackend)}
}
#[test]
fn explicit_budget_cannot_revoke_accounted_memory() {
    let manager=ModelRuntimeManager::new(4_294_967_296,RuntimeHostPolicy::Inline,Arc::new(NoLoad),60_000);
    let allocation=ExternalRuntimeAllocation {id:"test".into(),owner_id:"p15".into(),estimated_peak_bytes:5_000_000_000,
        observed_resident_bytes:None,observed_worker_bytes:None,sampled_at_millis:None,worker_included:false};
    assert_eq!(manager.memory_budget_bytes(),4_294_967_296);
    assert_eq!(manager.register_external_allocation(allocation.clone()),Err(RuntimeFailure::ResourceDenied));
    manager.set_memory_budget(8_000_000_000).unwrap();manager.register_external_allocation(allocation).unwrap();
    assert_eq!(manager.set_memory_budget(4_294_967_296),Err(RuntimeFailure::ResourceDenied));
    assert_eq!(manager.memory_budget_bytes(),8_000_000_000);
    manager.release_external_allocation("test");manager.set_memory_budget(4_294_967_296).unwrap();
}

#[test]
fn memory_preference_round_trips_and_refuses_non_positive() {
    let dir=std::env::temp_dir().join(format!("p15-memory-{}",uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(read_memory_preference(&dir),Ok(None));
    write_memory_preference(&dir,123).unwrap();
    assert_eq!(read_memory_preference(&dir),Ok(Some(123)));
    for bytes in [0,-1] {
        let missing=dir.join(format!("invalid-{bytes}"));
        assert_eq!(write_memory_preference(&missing,bytes),Err(RuntimeFailure::ResourceDenied));
        assert!(!missing.exists());
        assert!(!missing.join(RUNTIME_MEMORY_PREFERENCE_FILE).exists());
    }
    let file=dir.join(RUNTIME_MEMORY_PREFERENCE_FILE);
    std::fs::write(&file,"123").unwrap();
    assert_eq!(read_memory_preference(&dir),Ok(Some(123)));
    std::fs::write(&file,"123\n").unwrap();
    assert_eq!(read_memory_preference(&dir),Ok(Some(123)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn applying_the_memory_preference_sets_the_budget() {
    let dir=std::env::temp_dir().join(format!("p15-memory-{}",uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let manager=ModelRuntimeManager::new(1_000,RuntimeHostPolicy::Inline,Arc::new(NoLoad),60_000);
    assert_eq!(apply_memory_preference(&dir,&manager),Ok(()));
    assert_eq!(manager.memory_budget_bytes(),1_000);
    write_memory_preference(&dir,500).unwrap();
    assert_eq!(apply_memory_preference(&dir,&manager),Ok(()));
    assert_eq!(manager.memory_budget_bytes(),500);
    manager.register_external_allocation(ExternalRuntimeAllocation {
        id:"test".into(),owner_id:"p15".into(),estimated_peak_bytes:400,
        observed_resident_bytes:None,observed_worker_bytes:None,sampled_at_millis:None,worker_included:false,
    }).unwrap();
    write_memory_preference(&dir,399).unwrap();
    assert_eq!(apply_memory_preference(&dir,&manager),Err(RuntimeFailure::ResourceDenied));
    assert_eq!(manager.memory_budget_bytes(),500);
    manager.release_external_allocation("test");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_non_positive_saved_preference_is_refused() {
    let dir=std::env::temp_dir().join(format!("p15-memory-{}",uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file=dir.join(RUNTIME_MEMORY_PREFERENCE_FILE);
    for value in ["0","-5"] {
        std::fs::write(&file,value).unwrap();
        assert_eq!(read_memory_preference(&dir),Err(RuntimeFailure::ResourceDenied));
    }
    std::fs::write(&file,"0").unwrap();
    let manager=ModelRuntimeManager::new(1_000,RuntimeHostPolicy::Inline,Arc::new(NoLoad),60_000);
    assert_eq!(apply_memory_preference(&dir,&manager),Err(RuntimeFailure::ResourceDenied));
    assert_eq!(manager.memory_budget_bytes(),1_000);
    std::fs::remove_dir_all(&dir).unwrap();
}
