// codechi:test zit
use std::sync::{Arc, Mutex};

use aria_mcp::estate_host::launch_step::LaunchStep;
use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;
use crate::scratch::ScratchDir;

macro_rules! matrix_launch_cases {
    ($( $name:ident: $enabled:expr => $expected:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_matrix_launch($enabled, $expected);
            }
        )+
    };
}

matrix_launch_cases! {
    matrix_refresh_enabled_reports_one_launch: true => 1,
    matrix_refresh_disabled_reports_no_launch: false => 0,
}

fn assert_matrix_launch(enabled: bool, expected: usize) {
    let settings = ScratchDir::new("matrix-launch-settings");
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.settings_directory = Some(settings.path().to_path_buf());
    config.launches_matrix_refresh = enabled;
    let registry = EstateRegistry::new_inmemory();
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    let steps = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&steps);
    host.set_launch_probe(Arc::new(move |step| {
        observed.lock().expect("launch steps lock").push(step.clone());
    }));
    host.start().expect("the host must start");
    host.stop();
    let steps = steps.lock().expect("launch steps lock");
    assert_eq!(
        steps.iter().filter(|step| **step == LaunchStep::MatrixRefreshLaunched).count(),
        expected,
        "matrix refresh launch count for enabled={enabled}: {steps:?}"
    );
}

#[test]
fn matrix_refresh_uses_configured_launch_time() {
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Caller);
    config.launches_matrix_refresh = true;
    config.launch_now_ms = 1_234_567_000;
    let registry = EstateRegistry::new_inmemory();
    let estate = open_transient_mount(&registry);
    let coordinator = Arc::clone(&estate.coord);
    let handle = estate.handle;
    let mut host = EstateHost::new(estate, config);
    host.start().expect("the host must start");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let tier = loop {
        if let Some(tier) = coordinator.lock().expect("coordinator lock").matrix_tier(&handle) {
            break tier;
        }
        assert!(std::time::Instant::now() < deadline, "matrix refresh timed out");
        std::thread::yield_now();
    };
    assert_eq!(tier.decayed_as_of_ms, 1_234_567_000);
    host.stop();
}

#[test]
fn estate_host_launch_order_records_ort_before_every_duty_worker() {
    let settings = ScratchDir::new("launch-order-settings");
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.settings_directory = Some(settings.path().to_path_buf());

    let registry = EstateRegistry::new_inmemory();
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    let steps = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&steps);
    host.set_launch_probe(Arc::new(move |step| {
        observed.lock().expect("launch steps lock").push(step.clone());
    }));

    host.start().expect("the host must start");
    host.stop();

    let steps = steps.lock().expect("launch steps lock");
    assert_eq!(
        steps.iter().filter(|step| **step == LaunchStep::OrtLibraryRecorded).count(),
        1,
        "launch must record the ORT library exactly once before spawning workers: {steps:?}"
    );
    let ort_index = steps.iter().position(|step| *step == LaunchStep::OrtLibraryRecorded)
        .expect("ORT library recording must be observed");
    assert!(
        steps.iter().any(|step| matches!(step, LaunchStep::WorkerSpawned(name) if name.starts_with("estate-host-duty-"))),
        "launch must spawn at least one duty worker after recording the ORT library: {steps:?}"
    );
    for (index, step) in steps.iter().enumerate() {
        if let LaunchStep::WorkerSpawned(name) = step {
            assert!(
                ort_index < index,
                "worker {name} was spawned before the ORT library was recorded: {steps:?}"
            );
        }
    }
}
