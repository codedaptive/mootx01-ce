use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::EstateMountState;
use neuron_kit::autonomic_governor::AutonomicGovernor;

use crate::governor_graph_analytics_support::{make_governor, recording_handler};
use crate::topology_snapshot_support::{Sink, NOW};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Gate {
    Analytics,
    Centrality,
    Topology,
}

fn assert_refused_then_retried(gate: Gate) {
    for state in [EstateMountState::Quiesced, EstateMountState::Draining] {
        let (mut governor, coord, handle) = make_governor();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let writes = Arc::new(Mutex::new(Vec::new()));
        if gate == Gate::Topology {
            let pool = std::env::temp_dir().join(format!("topology-test-{}", uuid::Uuid::new_v4()));
            governor = AutonomicGovernor::new_for_testing_with_pool(
                Arc::clone(&coord), handle, u64::MAX,
                Some(Box::new(Sink(Arc::clone(&writes)))), u64::MAX,
                pool.join("pool"), pool.join("table"),
            ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(NOW)));
            governor.set_topology_window_ms(0);
        }
        governor.set_graph_analytics_cadence_ms(u64::MAX);
        governor.set_graph_centrality_cadence_ms(u64::MAX);
        if gate == Gate::Analytics {
            governor.set_graph_analytics_handler(recording_handler(Arc::clone(&calls)));
        }
        {
            let mut coord = coord.lock().unwrap();
            if state == EstateMountState::Quiesced {
                coord.quiesce(&handle).unwrap();
            } else {
                coord.force_mount_state(&handle, state);
            }
        }
        let mut tick = |now| {
            let report = governor.tick(now);
            match gate {
                Gate::Analytics => (report.graph_analytics_fired, calls.lock().unwrap().len()),
                Gate::Centrality => (report.graph_centrality_fired, usize::from(coord.lock().unwrap().graph_cache(&handle).is_some())),
                Gate::Topology => (report.topology_snapshot_fired, writes.lock().unwrap().len()),
            }
        };
        let t0 = UNIX_EPOCH + Duration::from_secs(NOW);
        let (fired, ran) = tick(t0);
        assert!(!fired, "{gate:?} {state:?}: refused tick fired");
        assert_eq!(ran, 0, "{gate:?} {state:?}: duty ran on refusal");

        coord.lock().unwrap().force_mount_state(&handle, EstateMountState::Mounted);
        let (fired, ran) = tick(t0 + Duration::from_secs(1));
        assert!(fired, "{gate:?} {state:?}: retry inside cadence did not fire");
        assert_eq!(ran, 1, "{gate:?} {state:?}: duty did not run once on retry");
    }
}

#[test]
fn signature_gated_analytics_refused_read_stamps_nothing() {
    let _guard = crate::serial::shared();
    assert_refused_then_retried(Gate::Analytics);
}

#[test]
fn signature_gated_centrality_refused_read_stamps_nothing() {
    let _guard = crate::serial::shared();
    assert_refused_then_retried(Gate::Centrality);
}

#[test]
fn signature_gated_topology_refused_read_stamps_nothing() {
    let _guard = crate::serial::shared();
    assert_refused_then_retried(Gate::Topology);
}

#[test]
fn signature_gated_analytics_refused_without_handler() {
    let _guard = crate::serial::shared();
    let (mut governor, coord, handle) = make_governor();
    coord.lock().unwrap().quiesce(&handle).unwrap();
    assert!(!governor.tick(UNIX_EPOCH + Duration::from_secs(NOW)).graph_analytics_fired);
}

#[test]
fn signature_gated_topology_without_duty_follows_cadence() {
    let _guard = crate::serial::shared();
    let (mut governor, coord, handle) = make_governor();
    coord.lock().unwrap().quiesce(&handle).unwrap();
    let now = UNIX_EPOCH + Duration::from_secs(NOW);
    assert!(governor.tick(now).topology_snapshot_fired);
    assert!(!governor.tick(now).topology_snapshot_fired);
}
