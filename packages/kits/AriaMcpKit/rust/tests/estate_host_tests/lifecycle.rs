// codechi:test zit
//! EstateHost lifecycle: N hosts start and stop cleanly (T1), close after join (T3),
//! idempotent start and stop (T6) and stop on drop (T7).

use std::sync::atomic::Ordering;

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

use super::support::coordinator_holds;

// ---------------------------------------------------------------------------
// T1: N hosts. Three `.host` hosts in one coordinator start, each with live
// workers, and each stop joins every worker it started, closes its own estate
// and reports no close error.
// ---------------------------------------------------------------------------

#[test]
fn t01_three_host_hosts_start_live_workers_and_each_stop_joins_closes_and_reports_clean() {
    let registry = EstateRegistry::new_inmemory();
    let (_pool, template) = hermetic_config(EstateHostOwnership::Host);
    let mut hosts: Vec<EstateHost> = (0..3)
        .map(|_| EstateHost::new(open_transient_mount(&registry), template.clone()))
        .collect();
    for host in hosts.iter_mut() {
        host.start().expect("a host must start");
    }
    // The count right after start is the number of worker loops started, so
    // each report's `workers_joined` is checked against its own host.
    let started: Vec<usize> = hosts.iter().map(|host| host.live_worker_count()).collect();
    for (index, live) in started.iter().enumerate() {
        assert!(*live > 0, "host {index} must have live workers after start");
    }
    for (index, host) in hosts.iter_mut().enumerate() {
        let report = host.stop();
        assert_eq!(report.live_workers_at_close, 0, "host {index} must have no live worker at close");
        assert_eq!(report.workers_joined, started[index], "host {index} must join every worker it started");
        assert!(report.closed, "host {index} must close its estate: {report:?}");
        assert_eq!(report.close_error, None, "host {index} must report no close error");
    }
}

// ---------------------------------------------------------------------------
// T3: close after join. A `.host` stop closes the estate, and the coordinator
// no longer holds the handle. A `.caller` stop never closes the estate, so the
// coordinator still holds the default's handle afterwards.
// ---------------------------------------------------------------------------

#[test]
fn t03_host_stop_closes_its_estate_once_the_workers_have_joined() {
    let registry = EstateRegistry::new_inmemory();
    let mount = open_transient_mount(&registry);
    let handle = mount.handle;
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(mount, config);
    host.start().expect("host must start");
    assert!(coordinator_holds(&registry, &handle), "the mount must be open before stop");

    let report = host.stop();

    assert!(report.closed, "a host stop must close the estate it owns: {report:?}");
    assert!(
        !coordinator_holds(&registry, &handle),
        "the coordinator must no longer hold the handle after a host stop"
    );
}

#[test]
fn t03_caller_stop_never_closes_the_default_estate() {
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle;
    let (_pool, config) = hermetic_config(EstateHostOwnership::Caller);
    let mut host = EstateHost::new(registry.default.clone(), config);
    host.start().expect("host must start");

    let report = host.stop();

    assert!(!report.closed, "a caller-owned stop must not close the default: {report:?}");
    // Nothing was attempted, so there is no close error to report either.
    assert_eq!(report.close_error, None, "a caller-owned stop attempts no close");
    assert!(
        coordinator_holds(&registry, &handle),
        "the default estate must stay open after a caller-owned stop"
    );
}

// ---------------------------------------------------------------------------
// T6: idempotence. A second start while running changes nothing. A second
// stop returns the same report, so the estate is closed once. A start after
// stop is an error.
// ---------------------------------------------------------------------------

#[test]
fn t06_start_twice_keeps_the_worker_count_and_stop_twice_returns_one_report() {
    let registry = EstateRegistry::new_inmemory();
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    host.start().expect("first start must succeed");
    let live = host.live_worker_count();
    assert!(live > 0, "workers must be live after the first start");

    host.start().expect("a second start while running is a no-op, not an error");
    assert_eq!(host.live_worker_count(), live, "a second start must not spawn more workers");

    let first = host.stop();
    let second = host.stop();

    assert_eq!(first, second, "a second stop must return the same report");
    assert!(first.closed, "the first stop must close the estate: {first:?}");
    assert_eq!(first.close_error, None, "the single close must succeed");
    assert!(host.start().is_err(), "start after stop must be an error");
}

// ---------------------------------------------------------------------------
// T7: drop. Dropping a started host stops it and joins its workers, so the
// shared live-worker counter is zero when drop returns.
// ---------------------------------------------------------------------------

#[test]
fn t07_dropping_a_started_host_stops_and_joins_every_worker() {
    let registry = EstateRegistry::new_inmemory();
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    host.start().expect("host must start");
    let counter = host.live_worker_counter();
    assert!(
        counter.load(Ordering::SeqCst) > 0,
        "workers must be live before the drop, or the drop checks nothing"
    );

    drop(host);

    assert_eq!(
        counter.load(Ordering::SeqCst),
        0,
        "Drop must stop and join every worker before it returns"
    );
}
