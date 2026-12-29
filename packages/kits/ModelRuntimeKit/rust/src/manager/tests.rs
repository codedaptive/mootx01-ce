// codechi:test zut
use super::*;
use super::test_setup::{
    assert_counted_unobserved, seed_busy_handoff, seed_gated, seed_loaded, seed_registered,
    while_unloading, NoFactory,
};
use std::sync::atomic::AtomicUsize;

// Direct seeding makes the granted-waiter hand-off gap deterministic without a production hook.
// Busy remains set while the backend mutex is free, so try_lock alone cannot exclude sampling.
#[test]
fn status_counts_a_busy_backend_with_a_free_mutex_as_unobserved_without_sampling() {
    // A one-hour idle timeout keeps loaded backends resident throughout these status probes.
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let samples = Arc::new(AtomicUsize::new(0));
    let backend = seed_busy_handoff(&manager, &samples);
    let free = backend.try_lock().is_ok();
    assert!(free, "the busy hand-off backend mutex must be free before status");

    let status = manager.status(now_millis());
    assert_eq!(status.observed_resident_bytes, None);
    assert_eq!(status.observed_worker_bytes, None);
    assert_eq!(status.unobserved_backends, 1);
    assert_eq!(samples.load(Ordering::SeqCst), 0);
    assert_eq!(status.physical_copies, 1);
    assert_eq!(status.loaded_packages, ["busy-pkg"]);
    assert_eq!(status.queued_requests, 1);
    assert_eq!(status.active_requests, 0);

    {
        let mut inner = manager.inner.lock().unwrap();
        inner.busy.remove("busy-pkg");
    }
    let status = manager.status(now_millis());
    assert_eq!(status.observed_resident_bytes, Some(5));
    assert_eq!(status.observed_worker_bytes, Some(7));
    assert_eq!(status.unobserved_backends, 0);
    assert_eq!(samples.load(Ordering::SeqCst), 1);
}

// The same directly seeded hand-off gap must not hide an idle sibling's memory sample.
#[test]
fn status_samples_an_idle_sibling_but_not_a_busy_backend_with_a_free_mutex() {
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let busy_samples = Arc::new(AtomicUsize::new(0));
    let idle_samples = Arc::new(AtomicUsize::new(0));
    let backend = seed_busy_handoff(&manager, &busy_samples);
    seed_loaded(&manager, "idle-pkg", 80, 120, &idle_samples);
    let free = backend.try_lock().is_ok();
    assert!(free, "the busy hand-off backend mutex must be free before status");

    let status = manager.status(now_millis());
    assert_eq!(status.observed_resident_bytes, Some(80));
    assert_eq!(status.observed_worker_bytes, Some(120));
    assert_eq!(status.unobserved_backends, 1);
    assert_eq!(busy_samples.load(Ordering::SeqCst), 0);
    assert_eq!(idle_samples.load(Ordering::SeqCst), 1);
    assert_eq!(status.physical_copies, 2);
}

#[test]
fn status_counts_a_package_loaded_while_its_idle_unload_runs() {
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let samples = Arc::new(AtomicUsize::new(0));
    let gate = seed_gated(&manager, 60, &samples);

    let ((during, unloaded_again), ()) = while_unloading(gate,
        || manager.release_idle(now_millis() + 3_600_000),
        || (manager.status(now_millis()), manager.unload_if_idle("a")));
    assert_counted_unobserved(&during, &samples);
    assert_eq!(during.reserved_bytes, 60);
    assert!(!unloaded_again);

    let after = manager.status(now_millis());
    assert!(after.loaded_packages.is_empty());
    assert_eq!(after.physical_copies, 0);
    assert_eq!(after.reserved_bytes, 0);
}

#[test]
fn status_counts_a_package_loaded_while_its_admission_eviction_runs() {
    let manager = ModelRuntimeManager::new(100, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let samples = Arc::new(AtomicUsize::new(0));
    let gate = seed_gated(&manager, 60, &samples);
    seed_registered(&manager, "b", 60);

    let (during, reserved) = while_unloading(gate, || manager.reserve(RuntimeReserveRequest {
        owner_id: "owner".into(), package_id: "b".into(), priority: RuntimePriority::Foreground,
        request_bytes: 0, deadline_millis: now_millis() + 60_000,
    }), || manager.status(now_millis()));
    assert_counted_unobserved(&during, &samples);
    assert_eq!(during.reserved_bytes, 60);

    assert!(reserved.is_ok());
    let after = manager.status(now_millis());
    assert!(after.loaded_packages.is_empty());
    assert_eq!(after.physical_copies, 0);
    assert_eq!(after.reserved_bytes, 60);
}

#[test]
fn status_counts_a_package_loaded_while_unload_if_idle_runs() {
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let samples = Arc::new(AtomicUsize::new(0));
    let gate = seed_gated(&manager, 60, &samples);

    let (during, unloaded) = while_unloading(gate,
        || manager.unload_if_idle("a"), || manager.status(now_millis()));
    assert_counted_unobserved(&during, &samples);
    assert_eq!(during.reserved_bytes, 60);

    assert!(unloaded);
    assert_eq!(manager.status(now_millis()).physical_copies, 0);
}

#[test]
fn status_counts_an_unloading_backend_with_a_free_mutex_as_unobserved_without_sampling() {
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker,
        Arc::new(NoFactory), 3_600_000);
    let samples = Arc::new(AtomicUsize::new(0));
    seed_loaded(&manager, "a", 5, 7, &samples);
    manager.inner.lock().unwrap().unloading.insert("a".into());

    assert_counted_unobserved(&manager.status(now_millis()), &samples);
}
