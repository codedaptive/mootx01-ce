//! Helpers shared by the EstateHost tests: the fixed preference timestamp, the
//! coordinator-holds probe and the start-failure configuration; and the fixture and
//! telemetry helpers for the host first-tick test in `host_first_tick.rs`: seeding
//! the wings, deriving the expected scans and selecting the estate's metric rows.

use aria_mcp::estate_host::{EstateHostConfig, EstateHostOwnership, EstatePidMarker};
use aria_mcp::estate_registry::EstateRegistry;
use cognition_kit::{run_constellation, run_keystones};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use intellectus_lib::StatSample;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};

use crate::hermetic_config::hermetic_config;
use crate::scratch::ScratchDir;

use super::expected_scan::ExpectedScan;
use super::first_tick_expectations::FirstTickExpectations;
use super::metric_row::MetricRow;

/// Fixed timestamp for the preference rows the recall-settings test writes.
/// Any value works; the rows only record when they were written.
pub(super) const NOW: i64 = 1_790_000_000_000;

/// Whether the registry's shared coordinator still has `handle` open. The
/// public `handles()` snapshot is the coordinator's own view of what is open.
pub(super) fn coordinator_holds(registry: &EstateRegistry, handle: &genius_locus_kit::EstateHandle) -> bool {
    registry.coord.lock().unwrap().handles().contains(handle)
}

/// A host-owned configuration whose marker sits in a directory that does not
/// exist. The returned scratch guards the pool and the marker's root.
pub(super) fn missing_directory_config() -> (ScratchDir, ScratchDir, EstateHostConfig) {
    let marker_root = ScratchDir::new("estate-host-start-failure");
    let (pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.marker = Some(EstatePidMarker {
        path: marker_root.join("no-such-directory").join("estate.pid"),
        contents: "4242\n".to_owned(),
    });
    (pool, marker_root, config)
}

/// The `Metric` samples named `name` whose `estate` tag is `estate`, in the order
/// Intellectus received them.
pub(super) fn estate_metrics(samples: &[StatSample], name: &str, estate: &str) -> Vec<MetricRow> {
    samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name: sample_name, value, tags, ts }
                if sample_name.as_str() == name
                    && tags.get("estate").map(String::as_str) == Some(estate) =>
            {
                Some(MetricRow { tags: tags.clone(), value: *value, ts: *ts })
            }
            _ => None,
        })
        .collect()
}

/// Captures one drawer into `wing` through the shared coordinator and returns its
/// id. The room is `r`, the room the test's tunnels name.
pub(super) fn capture_in_wing(coord: &EstateCoordinator, handle: &EstateHandle, wing: &str, content: &str) -> String {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "r",
        LatticeAnchor::udc("0"),
        "estate-host-first-tick",
        "test-embed-v1",
    );
    frame.wing = Some(wing.to_string());
    coord.capture(handle, frame, NOW).expect("capture must succeed").id
}

/// Files a `relates` tunnel between two captured drawers of `wing`. The source and
/// the target wing are both `wing`, because the per-wing read matches a tunnel by
/// its source wing text. The endpoints are the real captured ids, so the tunnel
/// joins live drawers.
pub(super) fn tunnel_within_wing(coord: &EstateCoordinator, handle: &EstateHandle, wing: &str, source: &str, target: &str) {
    let mut frame = TunnelCaptureFrame::new(wing, "r", wing, "r", "relates", "estate-host-first-tick");
    frame.source_drawer_id = Some(source.to_string());
    frame.target_drawer_id = Some(target.to_string());
    let estate = coord.estate_for(handle).expect("the estate must be open in the coordinator");
    estate.capture_tunnel(frame, NOW).expect("capture_tunnel must succeed");
}

/// The (node_count, community_count, value) tuple of the `community.assignment`
/// row that `scan` must produce. The value is the community count.
pub(super) fn community_tuple(scan: &ExpectedScan) -> (String, String, f64) {
    (scan.node_count.to_string(), scan.community_count.to_string(), scan.community_count as f64)
}

/// Runs the two recipes the host's graph-analytics handler runs for `wing`, on the
/// same coordinator and handle, and reads back the sizes they report. Both are
/// read-only. Keystones runs at the handler's depth of 100. The fixture's graphs
/// are far smaller than that, so its result must rank every node; the assertion
/// checks that, because a truncated result would understate the node count.
/// The timestamp is 0.0 because no row is emitted here: telemetry is off.
pub(super) fn derive_expected_scan(coord: &EstateCoordinator, handle: &EstateHandle, wing: &str) -> ExpectedScan {
    let keystones = run_keystones(coord, handle, wing, 100, 0.0)
        .expect("Keystones must run over the fixture wing");
    let constellation = run_constellation(coord, handle, wing, 0.0)
        .expect("Constellation must run over the fixture wing");
    let node_count: usize = constellation.communities.iter().map(Vec::len).sum();
    assert_eq!(
        keystones.len(),
        node_count,
        "Keystones over {wing} must rank every node of its graph, since its depth of 100 exceeds the fixture"
    );
    ExpectedScan { node_count, community_count: constellation.communities.len() }
}

/// Seeds the first-tick fixture described in `host_first_tick.rs` and expunges the drawers of
/// `retired`, then derives what the first tick must report for each wing. The
/// coordinator lock is released when this returns, so the caller can start a host,
/// which takes that lock.
pub(super) fn seed_first_tick_wings(registry: &EstateRegistry, handle: &EstateHandle) -> FirstTickExpectations {
    let coord = registry.coord.lock().expect("the coordinator lock must not be poisoned");

    let alpha: Vec<String> = (1..=6)
        .map(|i| capture_in_wing(&coord, handle, "alpha", &format!("alpha memory {i}")))
        .collect();
    // Two disjoint triangles, (0, 1, 2) and (3, 4, 5).
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3)] {
        tunnel_within_wing(&coord, handle, "alpha", &alpha[a], &alpha[b]);
    }

    let beta: Vec<String> = (1..=3)
        .map(|i| capture_in_wing(&coord, handle, "beta", &format!("beta memory {i}")))
        .collect();
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 0)] {
        tunnel_within_wing(&coord, handle, "beta", &beta[a], &beta[b]);
    }

    // The tunnels are filed while every drawer is live. Only then are the drawers
    // expunged.
    let retired: Vec<String> = (1..=4)
        .map(|i| capture_in_wing(&coord, handle, "retired", &format!("retired memory {i}")))
        .collect();
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 3)] {
        tunnel_within_wing(&coord, handle, "retired", &retired[a], &retired[b]);
    }
    for id in &retired {
        coord
            .expunge(handle, id, "estate host first-tick fixture", true, NOW, AdjectiveSensitivity::Normal, false)
            .expect("expunge must succeed");
    }

    // A guard on the fixture, not on the host. `retired` is the negative control:
    // its derived sizes are a refusal target only while the expunge leaves its
    // three tunnels in storage.
    let retired_tunnels = coord
        .all_tunnels(handle)
        .expect("the stored tunnels must read after the expunge")
        .iter()
        .filter(|tunnel| tunnel.source_wing == "retired")
        .count();
    assert_eq!(
        retired_tunnels, 3,
        "the expunge must leave the retired wing's three tunnels in storage"
    );

    // Derived while the lock is held, from the fixture as seeded.
    FirstTickExpectations {
        alpha: derive_expected_scan(&coord, handle, "alpha"),
        beta: derive_expected_scan(&coord, handle, "beta"),
        retired: derive_expected_scan(&coord, handle, "retired"),
    }
}
