use std::time::{Duration, Instant};

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;

use crate::hermetic_config::hermetic_config;
use crate::scratch::ScratchDir;

#[test]
fn root_rebuild_worker_yields_to_foreground_then_clears_pending() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("root-rebuild-worker");
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));

    let registry = EstateRegistry::new_inmemory();
    let record = EstateRecord::new("mounted", scratch.join("estates").join("mounted"));
    let runtime = RuntimeEstate::Sqlite {
        record,
        opening: EstateOpening::TRANSIENT,
        encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
    };
    let estate = registry.open_mount(runtime.clone()).expect("open estate");
    let key = "merkle_rollup_pending";
    registry.coord.lock().unwrap().set_meta(&estate.handle, key, "1").expect("mark rollup pending");
    registry.coord.lock().unwrap().close(&estate.handle).expect("close estate");
    drop(estate);

    let estate = registry.open_mount(runtime).expect("reopen estate");
    let handle = estate.handle;
    let ticket = registry.coord.lock().unwrap().foreground_gate().enter();
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Caller);
    config.duty_cadence_secs = 1;
    config.fast_cadence_secs = 1;
    config.slow_duty_secs = 1;
    let mut host = EstateHost::new(estate, config);
    host.start().expect("start host");

    assert!(registry.coord.lock().unwrap().meta(&handle, "estate_uuid").is_ok());
    assert_eq!(registry.coord.lock().unwrap().meta(&handle, key).unwrap().as_deref(), Some("1"));
    drop(ticket);

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut pending = registry.coord.lock().unwrap().meta(&handle, key).unwrap();
    while pending.as_deref() != Some("0") && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        pending = registry.coord.lock().unwrap().meta(&handle, key).unwrap();
    }
    host.stop();
    assert_eq!(pending.as_deref(), Some("0"), "root rebuild must clear the pending flag");
}
