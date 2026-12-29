// codechi:test rit
//! Drawer and KGFact query metrics carry the wall clock at emission. One
//! behaviour's tests with the window readers only they use, so the file runs
//! past 150 lines.
//!
//! §8 Timestamps
//!
//! A metric's ts is epoch seconds. The KGFact and Tunnel add metrics carry the
//! noun's own filed_at, which the store holds in epoch milliseconds, so a fact
//! filed at 1_700_000_000_500 ms must arrive as exactly 1_700_000_000.5. The
//! drawer and KGFact query metrics carry the wall clock read at emission, so
//! each ts must fall between a wall-clock read taken before the call and one
//! taken after it. Latency values keep their existing duration semantics and
//! are not asserted here.

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;

use crate::serial::global_lock;
use super::support::{
    CapturingSink, TelemetryReset, estate_tag_of, file_drawer_in_wing, install_enabled_sink,
    make_fresh_store, sample_drawer, sample_kgfact, tid,
};

/// Metric names a drawer query emits: one sample each, both carrying the
/// `query` tag.
const DRAWER_QUERY_METRICS: [&str; 2] = [
    "locuskit.drawer.query_latency_ms",
    "locuskit.drawer.query_result_count",
];

/// Metric name a KGFact query emits: one sample, carrying the `query` tag.
const KGFACT_QUERY_METRICS: [&str; 1] = ["locuskit.kgfact.query_result_count"];

/// Current wall-clock time in epoch seconds. Read on either side of a query to
/// bracket the ts that the query's emission stamps.
fn wall_clock_epoch_secs() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock must be after the Unix epoch")
        .as_secs_f64()
}

/// Checks the metrics that one query emitted for this estate under `query_label`.
/// Each name in `names` must have exactly one sample, and its ts must lie in the
/// closed window [before, after]. Returns one line per violation, so a single run
/// reports every label that is wrong.
fn window_violations(
    sink: &CapturingSink,
    estate: &str,
    names: &[&str],
    query_label: &str,
    before: f64,
    after: f64,
) -> Vec<String> {
    let mut violations = Vec::new();
    for name in names {
        let samples: Vec<StatSample> = sink
            .samples_for_estate(name, estate)
            .into_iter()
            .filter(|s| match s {
                StatSample::Metric { tags, .. } => {
                    tags.get("query").map(String::as_str) == Some(query_label)
                }
                StatSample::Event { .. } => false,
            })
            .collect();
        match samples.as_slice() {
            [StatSample::Metric { ts, .. }] => {
                if !(before <= *ts && *ts <= after) {
                    violations.push(format!(
                        "query={query_label} {name}: ts {ts} is outside the wall-clock window [{before}, {after}]"
                    ));
                }
            }
            other => violations.push(format!(
                "query={query_label} {name}: expected exactly one sample for estate {estate}; got {}",
                other.len()
            )),
        }
    }
    violations
}

/// Runs `query` under a fresh enabled sink. Returns the query's result with the
/// window violations for the metrics it emitted under `label`.
fn query_window<T>(
    estate: &str,
    names: &[&str],
    label: &str,
    query: impl FnOnce() -> T,
) -> (T, Vec<String>) {
    let sink = install_enabled_sink();
    let before = wall_clock_epoch_secs();
    let result = query();
    let after = wall_clock_epoch_secs();
    let violations = window_violations(&sink, estate, names, label, before, after);
    (result, violations)
}

/// Every Rust drawer query label emits both metrics with ts inside the
/// wall-clock window around the call. Covers the empty-wing early return
/// (label "wing", count 0), a non-empty wing, "all", and the four bounded scans.
/// The bounded labels are the strings the in-memory store passes:
/// "all_bounded_structured" and "all_bounded_structured_desc" are the projected
/// scans, not "all_bounded_projected". Every label runs before the assertion, so
/// one run lists every violation.
#[test]
fn drawer_query_timestamp_in_wall_clock_window() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let mut violations = Vec::new();

    // "wing", empty: no node named "Window Empty" exists, so the emitter sits on
    // the early return.
    let empty_store = make_fresh_store();
    let estate = estate_tag_of(&empty_store);
    let (rows, v) = query_window(&estate, &DRAWER_QUERY_METRICS, "wing", || {
        empty_store.drawers_in_wing("Window Empty").expect("drawers_in_wing must succeed")
    });
    assert!(rows.is_empty(), "setup: no drawer may be filed under Window Empty");
    violations.extend(v);

    // "wing", non-empty: one drawer filed in a room under the wing.
    let wing_store = make_fresh_store();
    let estate = estate_tag_of(&wing_store);
    Intellectus::set_enabled(false);
    file_drawer_in_wing(&wing_store, "Window Wing", "Window Room", "w1");
    let (rows, v) = query_window(&estate, &DRAWER_QUERY_METRICS, "wing", || {
        wing_store.drawers_in_wing("Window Wing").expect("drawers_in_wing must succeed")
    });
    assert_eq!(rows.len(), 1, "setup: Window Wing must return its one drawer");
    violations.extend(v);

    // "all" and the four bounded scans, over one store holding two drawers.
    let all_store = make_fresh_store();
    let estate = estate_tag_of(&all_store);
    Intellectus::set_enabled(false);
    all_store.add_drawer(&sample_drawer("a1"), 1_000_000).expect("add_drawer a1");
    all_store.add_drawer(&sample_drawer("a2"), 1_000_001).expect("add_drawer a2");

    let (rows, v) = query_window(&estate, &DRAWER_QUERY_METRICS, "all", || {
        all_store.all_drawers().expect("all_drawers must succeed")
    });
    assert_eq!(rows.len(), 2, "setup: all_drawers must return both drawers");
    violations.extend(v);

    type BoundedScan = fn(&InMemoryDrawerStore, Option<usize>) -> Result<Vec<Drawer>, LocusKitError>;
    let bounded_scans: [(&str, BoundedScan); 4] = [
        ("all_bounded", <InMemoryDrawerStore as DrawerStore>::all_drawers_bounded),
        ("all_bounded_structured", <InMemoryDrawerStore as DrawerStore>::all_drawers_bounded_projected),
        ("all_bounded_desc", <InMemoryDrawerStore as DrawerStore>::all_drawers_bounded_desc),
        (
            "all_bounded_structured_desc",
            <InMemoryDrawerStore as DrawerStore>::all_drawers_bounded_projected_desc,
        ),
    ];
    for (label, scan) in bounded_scans {
        let (rows, v) = query_window(&estate, &DRAWER_QUERY_METRICS, label, || {
            scan(&all_store, None).expect("bounded scan must succeed")
        });
        assert_eq!(rows.len(), 2, "setup: {label} must return both drawers");
        violations.extend(v);
    }

    assert!(
        violations.is_empty(),
        "drawer query ts must lie in the wall-clock window:\n{}",
        violations.join("\n")
    );
}

/// Every Rust KGFact query label (drawer, all, timeline) emits its result count
/// with ts inside the wall-clock window around the call. The facts are filed
/// with monitoring off, so only the query emission is sampled. The result
/// count is not asserted: kg_facts_for_drawer and all_kg_facts run a derivation
/// filter after the emission, and the sample is what this test checks.
#[test]
fn kg_fact_query_timestamp_in_wall_clock_window() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer kd1");
    store.add_kg_fact(&sample_kgfact("f1", "kd1")).expect("add_kg_fact f1");
    store.add_kg_fact(&sample_kgfact("f2", "kd1")).expect("add_kg_fact f2");

    let mut violations = Vec::new();
    let (_, v) = query_window(&estate, &KGFACT_QUERY_METRICS, "drawer", || {
        store.kg_facts_for_drawer(&tid("kd1")).expect("kg_facts_for_drawer must succeed")
    });
    violations.extend(v);
    let (_, v) = query_window(&estate, &KGFACT_QUERY_METRICS, "all", || {
        store.all_kg_facts().expect("all_kg_facts must succeed")
    });
    violations.extend(v);
    let (_, v) = query_window(&estate, &KGFACT_QUERY_METRICS, "timeline", || {
        store.all_kg_facts_including_retired().expect("all_kg_facts_including_retired must succeed")
    });
    violations.extend(v);

    assert!(
        violations.is_empty(),
        "KGFact query ts must lie in the wall-clock window:\n{}",
        violations.join("\n")
    );
}
