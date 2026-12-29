// codechi:test rit
//! A started host runs the per-wing graph analytics on its first governor tick, for
//! every wing that holds a live drawer, stamped with the tick's time.

use std::sync::Arc;
use std::time::Duration;

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;
use intellectus_lib::{Intellectus, NoOpSink};
use uuid::Uuid;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

use super::capturing_sink::CapturingSink;
use super::support::{community_tuple, estate_metrics, seed_first_tick_wings};

// ---------------------------------------------------------------------------
// Host first tick. Not a T case. A started host runs the per-wing graph
// analytics on its first governor tick: Keystones (topK 100), then
// ConstellationLens, for every wing that holds a live drawer. The observation is
// the telemetry the recipes emit: the community.assignment and centrality.score
// rows tagged with this estate, read from Intellectus after a real start and stop.
//
// Fixture, in a transient estate (which seeds no charter drawers). `alpha` is two
// disjoint triangles: six drawers and six tunnels. `beta` is one triangle: three
// drawers and three tunnels. `retired` is a four-drawer path with three tunnels,
// and all four of its drawers are expunged after the tunnels exist. It holds no
// live drawer, so the handler never scans it. Nine drawers are live.
//
// The sizes in the rows are not the drawer counts. `recall_tunnels` returns a
// wing's stored tunnels together with a containment tunnel for each estate-tree
// edge whose child resolves to the queried wing (GeniusLocusKit
// `recall_tunnels_with_ceiling` keeps only those edges), and each recipe takes an
// edge from every returned tunnel whose two endpoints are set. So a scanned
// wing's graph is its own drawers plus that wing's own structural nodes. Other
// wings' nodes and the root's edges to them are not in it, so the graphs are not
// padded by a shared structure and the sizes differ by each wing's own drawers,
// tunnels and structural nodes. The expected sizes are not written here: seeding
// derives them by running the same two recipes over each wing.
//
// Order marker. The graph-centrality producer runs after the analytics handler on
// the same governor thread in the same tick. Its centrality.score (node_count 9)
// arriving therefore means the handler has finished, or that it never existed.
// The test waits for that row, stops the host (which joins the governor), and
// only then reads the samples. The wait has a ceiling, not a duration: a healthy
// first tick reaches the marker in well under a second.
// ---------------------------------------------------------------------------

/// Ceiling on the wait for the order marker. A healthy first tick reaches it in
/// well under a second. The bound only matters when the governor never reaches
/// the producer, and then the test fails instead of hanging.
const FIRST_TICK_CEILING: Duration = Duration::from_secs(30);

#[test]
fn host_first_tick_runs_graph_analytics_for_every_live_wing() {
    // Every report! site on every test thread reads Intellectus's global sink
    // and gate, so a writer-only lock cannot isolate this telemetry capture.
    if crate::reexec::run_in_child() {
        return;
    }

    let registry = EstateRegistry::new_inmemory();
    let mount = open_transient_mount(&registry);
    let handle = mount.handle;
    // The estate tag the governor writes: the uppercase hyphenated id of the
    // handle's bytes.
    let estate = Uuid::from_bytes(handle.estate_uuid).to_string().to_uppercase();
    // The expectations are derived inside seeding, before any sink is installed and
    // before monitoring is enabled below. Intellectus starts disabled in this child
    // process, so the recipe calls that derive them emit no rows.
    let expected = seed_first_tick_wings(&registry, &handle);

    // Attribution guard. A row names its wing only through its node_count, so the
    // three wings' sizes must be pairwise distinct, and none may equal 9, the
    // producer's count. Otherwise a row could not be pinned to one wing or to the
    // producer.
    let sizes = [expected.alpha.node_count, expected.beta.node_count, expected.retired.node_count];
    let mut distinct = sizes.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(
        distinct.len() == sizes.len() && !sizes.contains(&9),
        "the fixture's wings need pairwise distinct graph sizes, none equal to the producer's 9: alpha {}, beta {}, retired {}",
        sizes[0],
        sizes[1],
        sizes[2]
    );

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    // The pool is bound before the host, so the host drops first.
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(mount, config);
    host.start().expect("host must start");

    // Wait only for the producer's order marker. Missing recipe rows must fail
    // their assertions below rather than timing out this wait.
    {
        let (samples, _) = sink.changed.wait_timeout_while(
            sink.samples.lock().unwrap(), FIRST_TICK_CEILING,
            |samples| !estate_metrics(samples, "centrality.score", &estate)
                .iter().any(|row| row.tag("node_count") == "9"),
        ).unwrap();
        let centrality = estate_metrics(&samples, "centrality.score", &estate);
        assert!(centrality.iter().any(|row| row.tag("node_count") == "9"),
            "the first governor tick never emitted the producer's centrality.score (node_count 9) for estate {estate} within {FIRST_TICK_CEILING:?}; centrality.score rows seen: {centrality:?}");
    }

    // Stop joins the governor and the workers, so nothing can emit after this snapshot.
    host.stop();
    let samples = sink.all_samples();
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));

    // The expected values are the recipes' own results, derived during seeding.
    // Retired holds no live drawer, so no row may carry its node_count.
    let (alpha, beta) = (&expected.alpha, &expected.beta);
    let retired_nodes = expected.retired.node_count.to_string();

    // 1. Constellation: one community.assignment for each wing that holds live
    //    drawers, with the community count as its value.
    let communities = estate_metrics(&samples, "community.assignment", &estate);
    let mut community_pairs: Vec<(String, String, f64)> = communities
        .iter()
        .map(|row| (row.tag("node_count").to_owned(), row.tag("community_count").to_owned(), row.value))
        .collect();
    community_pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut expected_pairs = vec![community_tuple(alpha), community_tuple(beta)];
    expected_pairs.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        community_pairs,
        expected_pairs,
        "expected one community.assignment for alpha (node_count {}, community_count {}) and one for beta (node_count {}, community_count {}), and none for retired (node_count {}), for estate {estate}; the left side is the rows seen",
        alpha.node_count,
        alpha.community_count,
        beta.node_count,
        beta.community_count,
        retired_nodes
    );
    assert!(
        communities.iter().all(|row| row.tag("node_count") != retired_nodes.as_str()),
        "retired holds no live drawer, so it must emit no community.assignment (node_count {retired_nodes}) for estate {estate}; the rows seen: {communities:?}"
    );

    // 2. Keystones once per live wing, plus the producer once over the nine live drawers.
    let centrality = estate_metrics(&samples, "centrality.score", &estate);
    let mut node_counts: Vec<String> =
        centrality.iter().map(|row| row.tag("node_count").to_owned()).collect();
    node_counts.sort();
    let mut expected_counts = vec![alpha.node_count.to_string(), beta.node_count.to_string(), "9".to_owned()];
    expected_counts.sort();
    assert_eq!(
        node_counts,
        expected_counts,
        "expected three centrality.score rows for estate {estate}: Keystones for alpha (node_count {}), Keystones for beta (node_count {}), and the producer over the nine live drawers (node_count 9); the left side is the node_counts seen",
        alpha.node_count,
        beta.node_count
    );
    assert!(
        node_counts.iter().all(|count| count.as_str() != retired_nodes.as_str()),
        "retired holds no live drawer, so no centrality.score row may carry its node_count {retired_nodes} for estate {estate}; the node_counts seen: {node_counts:?}"
    );

    // 3. Time. Each recipe row must carry the tick's injected timestamp, bit for
    //    bit, the same instant the producer's row carries. The handler takes the
    //    tick's `now` rather than reading a clock (docs/reference/NEURONKIT_SPEC.md,
    //    "Governor duties: graph analytics and HNSW reclaim"). The Swift twin is
    //    hostFirstTickStampsEveryWingsGraphAnalyticsWithTheGovernorsNow
    //    (Tests/Integration/AriaResidentIntegrationTests/EstateHostTests+FirstTickGovernorNow.swift:52), which pins the governor
    //    clock and asserts the exact instant.
    let producer = centrality
        .iter()
        .find(|row| row.tag("node_count") == "9")
        .expect("the producer row was present in the poll and is asserted above");
    for row in communities.iter().chain(centrality.iter().filter(|row| row.tag("node_count") != "9")) {
        assert_eq!(
            row.ts.to_bits(),
            producer.ts.to_bits(),
            "a recipe row must carry the tick's timestamp {:?} bit for bit; the row {row:?} carries {:?}",
            producer.ts,
            row.ts
        );
    }
}
