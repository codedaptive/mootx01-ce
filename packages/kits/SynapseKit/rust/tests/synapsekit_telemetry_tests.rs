// codechi:test rit
// Over 150 lines: `in_child` re-runs each test by the path `module_path!()` gives in this
// module, so every test must stay in this one module; moving them would change logic.

//! SynapseKit telemetry integration tests.
//!
//!   §1 Disabled gate: no metric emitted when monitoring is OFF.
//!   §2 Enabled gate: metrics emitted when monitoring is ON.
//!   §3 Metric shapes: names, tags, and values match the synapsekit.* spec.
//!   §4 Conformance: results are byte-identical with monitoring on and off.
//!
//! Notes on global state isolation:
//!   VectorStore operations call Intellectus via the report! macro, which
//!   uses the process-wide Intellectus singleton (enabled flag + installed
//!   sink). This file is a module of the crate's one test program
//!   (tests/main.rs), so every other module's tests share the process and
//!   run in parallel with these.
//!
//!   A lock cannot isolate these tests on its own: every VectorStore
//!   operation in every module emits into whatever sink is installed while
//!   monitoring is enabled, so an `add_payload` in another module would land
//!   an extra sample in this file's capturing sink and break its exact-count
//!   assertions unless every test in the program took the lock. So each test
//!   re-runs itself alone in a child process of the one program (see
//!   `in_child`): the parent never touches the singleton, and the child runs
//!   only that test, so nothing else emits into its sink.
//!
//!   In the child, each test still holds `crate::serial::global_lock()`, the
//!   program's one lock for process-wide state, for its entire duration.
//!
//!   Lock poisoning: if a prior test panicked while holding the lock,
//!   `global_lock()` recovers the guard so subsequent tests can still run.
//!   Each test restores the global state to disabled + NoOpSink before
//!   releasing, limiting cross-test contamination to the single panicking
//!   test.

use std::sync::{Arc, Mutex};

use engram_lib::Engram;
use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use persistence_kit::{inmemory::InMemoryStorage, Column, Storage, StoragePredicate, TypedValue};
use uuid::Uuid;
use synapsekit::{VectorPayload, VectorPayloadInput, VectorStore};

use crate::serial::global_lock;

// ---- Helper: child-process re-run ----

/// Set in the child process: there a test runs its body. Unset in the parent,
/// where the test re-runs itself in a child instead.
const CHILD_ENV: &str = "SYNAPSEKIT_TELEMETRY_CHILD";

/// In the child process, returns `true` and the caller runs its body. In the
/// parent, re-runs `test` (a test of this module) alone in a fresh process of
/// this test program with `--exact --test-threads=1`, asserts the child exited
/// 0 and printed `test result: ok. 1 passed`, and returns `false`, so the
/// caller returns without touching the Intellectus singleton.
///
/// The pass line, not only the exit status, is checked: a filter that matches
/// no test also exits 0, and so does an ignored test (`0 passed; 1 ignored`).
fn in_child(test: &str) -> bool {
    if std::env::var_os(CHILD_ENV).is_some() {
        return true;
    }
    // module_path!() is `main::synapsekit_telemetry_tests`; libtest names the
    // test by the path below the crate root.
    let module = module_path!().split_once("::").map_or(module_path!(), |(_, rest)| rest);
    let name = format!("{module}::{test}");
    let exe = std::env::current_exe().expect("the test program's path must be known");
    let output = std::process::Command::new(exe)
        .args([name.as_str(), "--exact", "--test-threads=1"])
        .env(CHILD_ENV, "1")
        .output()
        .expect("the child test process must start");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("test result: ok. 1 passed"),
        "child test `{name}` must run and pass ({})\n--- child stdout ---\n{stdout}\n--- child stderr ---\n{stderr}",
        output.status
    );
    false
}

// ---- Helper: capturing sink ----

/// Records every received StatSample. Thread-safe via Mutex.
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()) }
    }

    fn count(&self) -> usize {
        self.samples.lock().unwrap().len()
    }

    fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// ---- Helper: fresh store ----

/// Opens a fresh InMemory VectorStore for each test.
fn make_fresh_store() -> VectorStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    VectorStore::open(storage).expect("open must succeed on InMemory backend")
}

/// A fixed deterministic engram for tests.
fn test_engram() -> Engram {
    Engram::new(
        0xCAFE_BABE_DEAD_BEEFu64,
        0x0123_4567_89AB_CDEFu64,
        0xFFFF_0000_FFFF_0000u64,
        0x0000_FFFF_0000_FFFFu64,
    )
}

// ---- §1 Disabled gate ----

/// add_vector must not emit when monitoring is disabled.
#[test]
fn add_vector_no_metric_when_disabled() {
    if !in_child("add_vector_no_metric_when_disabled") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");

    assert_eq!(sink.count(), 0,
        "add_vector must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

/// find_nearest must not emit when monitoring is disabled.
#[test]
fn find_nearest_no_metric_when_disabled() {
    if !in_child("find_nearest_no_metric_when_disabled") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");
    let _ = store.find_nearest(&test_engram(), "minilm", 5)
        .expect("find_nearest must succeed");

    assert_eq!(sink.count(), 0,
        "find_nearest must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

/// find_by_keyword must not emit when monitoring is disabled.
#[test]
fn find_by_keyword_no_metric_when_disabled() {
    if !in_child("find_by_keyword_no_metric_when_disabled") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let store = make_fresh_store();
    let _ = store.find_by_keyword("drawer", 10)
        .expect("find_by_keyword must succeed");

    assert_eq!(sink.count(), 0,
        "find_by_keyword must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

// ---- §2 Enabled gate ----

/// add_vector must emit exactly one metric when monitoring is enabled.
#[test]
fn add_vector_emits_one_metric_when_enabled() {
    if !in_child("add_vector_emits_one_metric_when_enabled") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");

    assert_eq!(sink.count(), 1,
        "add_vector must emit exactly one metric; got {}", sink.count());

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// find_nearest must emit exactly two metrics (latency + result count)
/// when monitoring is enabled.
#[test]
fn find_nearest_emits_two_metrics_when_enabled() {
    if !in_child("find_nearest_emits_two_metrics_when_enabled") { return; }
    let _guard = global_lock();

    // Insert the vector with monitoring off so the add_vector emit
    // does not contaminate the find_nearest metric count.
    Intellectus::set_enabled(false);
    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = store.find_nearest(&test_engram(), "minilm", 5)
        .expect("find_nearest must succeed");

    // Count only synapsekit.* metrics. Other kits lower in the dependency
    // chain (e.g. SubstrateKernel via EngramLib) may emit their own
    // metrics into this sink when monitoring is enabled; we assert only
    // on the SynapseKit emissions.
    let vk_count = sink.all_samples().into_iter().filter(|s| {
        if let StatSample::Metric { name, .. } = s { name.starts_with("synapsekit.") } else { false }
    }).count();
    assert_eq!(vk_count, 2,
        "find_nearest must emit 2 synapsekit.* metrics (latency + result_count); got {}", vk_count);

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// find_by_keyword must emit exactly one metric when monitoring is enabled.
#[test]
fn find_by_keyword_emits_one_metric_when_enabled() {
    if !in_child("find_by_keyword_emits_one_metric_when_enabled") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    let _ = store.find_by_keyword("drawer", 10)
        .expect("find_by_keyword must succeed");

    assert_eq!(sink.count(), 1,
        "find_by_keyword must emit exactly one metric; got {}", sink.count());

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// ---- §3 Metric shapes ----

/// add_vector emits synapsekit.index.insert_latency_ms with correct shape.
#[test]
fn add_vector_insert_latency_metric_shape() {
    if !in_child("add_vector_insert_latency_metric_shape") { return; }
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");

    let samples = sink.all_samples();
    assert_eq!(samples.len(), 1, "expected 1 sample from add_vector");

    if let Some(StatSample::Metric { name, value, tags, .. }) = samples.first() {
        assert_eq!(name, "synapsekit.index.insert_latency_ms",
            "insert latency must be named synapsekit.index.insert_latency_ms");
        assert!(*value >= 0.0, "latency_ms must be non-negative; got {}", value);
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("SynapseKit"),
            "insert latency must carry kit=SynapseKit tag");
        assert_eq!(tags.get("model_id").map(|s| s.as_str()), Some("minilm"),
            "insert latency must carry model_id=minilm tag");
    } else {
        panic!("expected a Metric sample; got {:?}", samples.first());
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// find_nearest emits synapsekit.search.latency_ms and
/// synapsekit.search.result_count with correct shapes.
#[test]
fn find_nearest_metric_shapes() {
    if !in_child("find_nearest_metric_shapes") { return; }
    let _guard = global_lock();

    // Insert with monitoring off to isolate the find_nearest metrics.
    Intellectus::set_enabled(false);
    let store = make_fresh_store();
    store.add_vector("d1", &test_engram(), "minilm", "1.0", 1_700_000_000)
        .expect("add_vector must succeed");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = store.find_nearest(&test_engram(), "minilm", 5)
        .expect("find_nearest must succeed");

    // Filter to synapsekit.* metrics only. Lower-layer kits (e.g.
    // SubstrateKernel via EngramLib) may emit their own metrics into
    // this sink; we assert only on the SynapseKit namespace.
    let vk_samples: Vec<StatSample> = sink.all_samples().into_iter().filter(|s| {
        if let StatSample::Metric { name, .. } = s { name.starts_with("synapsekit.") } else { false }
    }).collect();
    assert_eq!(vk_samples.len(), 2,
        "find_nearest must emit 2 synapsekit.* metrics; got {}", vk_samples.len());

    if let Some(StatSample::Metric { name, value, tags, .. }) = vk_samples.get(0) {
        assert_eq!(name, "synapsekit.search.latency_ms");
        assert!(*value >= 0.0, "latency must be non-negative");
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("SynapseKit"));
        assert_eq!(tags.get("model_id").map(|s| s.as_str()), Some("minilm"));
    } else {
        panic!("expected Metric at index 0; got {:?}", vk_samples.get(0));
    }

    if let Some(StatSample::Metric { name, value, tags, .. }) = vk_samples.get(1) {
        assert_eq!(name, "synapsekit.search.result_count");
        // One vector was inserted for "minilm", find_nearest returns 1.
        assert_eq!(*value, 1.0,
            "result_count must equal number of matches returned; got {}", value);
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("SynapseKit"));
        assert_eq!(tags.get("model_id").map(|s| s.as_str()), Some("minilm"));
    } else {
        panic!("expected Metric at index 1; got {:?}", vk_samples.get(1));
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// find_by_keyword emits synapsekit.search.keyword_result_count with correct shape.
#[test]
fn find_by_keyword_metric_shape() {
    if !in_child("find_by_keyword_metric_shape") { return; }
    let _guard = global_lock();

    // Insert 3 vector items with monitoring off.
    Intellectus::set_enabled(false);
    let store = make_fresh_store();
    for i in 1u64..=3 {
        let engram = Engram::new(i, i * 2, i * 3, i * 4);
        store.add_vector(
            &format!("drawer-{}", i),
            &engram,
            "minilm",
            "1.0",
            1_700_000_000 + i as i64,
        ).expect("add_vector must succeed");
    }

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = store.find_by_keyword("drawer", 10)
        .expect("find_by_keyword must succeed");

    let samples = sink.all_samples();
    assert_eq!(samples.len(), 1, "find_by_keyword must emit 1 metric; got {}", samples.len());

    if let Some(StatSample::Metric { name, value, tags, .. }) = samples.first() {
        assert_eq!(name, "synapsekit.search.keyword_result_count");
        assert_eq!(*value, 3.0,
            "keyword_result_count must equal 3 (one per distinct drawer); got {}", value);
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("SynapseKit"));
    } else {
        panic!("expected Metric; got {:?}", samples.first());
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// add_payloads tags synapsekit.index.batch_insert_latency_ms with the number
/// of inputs it was given, rows routed into a building shadow generation
/// included (SYNAPSEKIT_SPEC § 8). The batch holds two shadow rows and one serving
/// row, so a tag that counts only the serving rows (1) or only the shadow rows
/// (2) fails. The Swift twin, addPayloadsBatchSizeCountsShadowRows, asserts the
/// same.
#[test]
fn add_payloads_batch_size_counts_shadow_rows() {
    if !in_child("add_payloads_batch_size_counts_shadow_rows") { return; }
    let _guard = global_lock();

    // Seed both models and open shadow-m's shadow with monitoring off, so the
    // sink holds only the mixed batch's samples.
    Intellectus::set_enabled(false);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = VectorStore::open(storage.clone()).expect("open must succeed on InMemory backend");
    let input = |item_id: &str, model_id: &str| VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(&[0.1, 0.2, 0.3]),
        model_id: model_id.to_string(),
        model_version: "1.0".to_string(),
        filed_at_ms: 1_700_000_000,
    };
    let generations = |item_id: &str| -> Vec<i64> {
        let predicate = StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(item_id.to_string()));
        storage.row_store().query("vectors", Some(&predicate), &[], None, None)
            .expect("vectors query must succeed")
            .iter()
            .filter_map(|r| match r.get("generation") {
                Some(TypedValue::Int(g)) => Some(*g),
                _ => None,
            })
            .collect()
    };
    store.add_payloads(&[input("serving-0", "serving-m"), input("shadow-0", "shadow-m")])
        .expect("seed add_payloads must succeed");
    let shadows = store.begin_shadow_generation(&["shadow-m"])
        .expect("begin_shadow_generation must succeed");
    assert_eq!(shadows["shadow-m"], 1, "setup: shadow-m's first shadow must be generation 1");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    store.add_payloads(&[
        input("shadow-1", "shadow-m"),
        input("serving-1", "serving-m"),
        input("shadow-2", "shadow-m"),
    ]).expect("mixed add_payloads must succeed");

    // The batch was mixed: its shadow-m rows went to the shadow generation and
    // its serving-m row to the serving one.
    assert_eq!(generations("shadow-1"), vec![1], "shadow-1 must land in the shadow generation");
    assert_eq!(generations("shadow-2"), vec![1], "shadow-2 must land in the shadow generation");
    assert_eq!(generations("serving-1"), vec![0], "serving-1 must land in the serving generation");

    let batch_samples: Vec<StatSample> = sink.all_samples().into_iter().filter(|s| {
        matches!(s, StatSample::Metric { name, .. } if name == "synapsekit.index.batch_insert_latency_ms")
    }).collect();
    assert_eq!(batch_samples.len(), 1,
        "add_payloads must emit exactly one batch_insert_latency_ms; got {}", batch_samples.len());

    if let Some(StatSample::Metric { value, tags, .. }) = batch_samples.first() {
        assert!(*value >= 0.0, "batch latency must be non-negative; got {}", value);
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("SynapseKit"));
        assert_eq!(tags.get("batch_size").map(|s| s.as_str()), Some("3"),
            "batch_size must count all 3 inputs, the 2 shadow rows included");
    } else {
        panic!("expected a Metric sample; got {:?}", batch_samples.first());
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// ---- §4 Conformance gate ----

/// find_nearest results are byte-identical with monitoring disabled and enabled.
#[test]
fn find_nearest_results_unchanged_by_telemetry() {
    if !in_child("find_nearest_results_unchanged_by_telemetry") { return; }
    let _guard = global_lock();

    let probe = Engram::new(
        0xAAAA_AAAA_AAAA_AAAAu64,
        0xBBBB_BBBB_BBBB_BBBBu64,
        0xCCCC_CCCC_CCCC_CCCCu64,
        0xDDDD_DDDD_DDDD_DDDDu64,
    );
    let engrams: Vec<(&str, Engram)> = vec![
        ("d1", Engram::new(
            0xAAAA_AAAA_AAAA_AAAAu64,
            0xBBBB_BBBB_BBBB_BBBBu64,
            0xCCCC_CCCC_CCCC_CCCCu64,
            0xDDDD_DDDD_DDDD_DDDDu64,
        )),
        ("d2", Engram::new(
            0xFFFF_FFFF_FFFF_FFFFu64,
            0x0000_0000_0000_0000u64,
            0xFFFF_FFFF_FFFF_FFFFu64,
            0x0000_0000_0000_0000u64,
        )),
        ("d3", Engram::new(
            0x1234_5678_9ABC_DEF0u64,
            0xFEDC_BA98_7654_3210u64,
            0x0F0F_0F0F_0F0F_0F0Fu64,
            0xF0F0_F0F0_F0F0_F0F0u64,
        )),
    ];

    // Run with monitoring OFF.
    Intellectus::set_enabled(false);
    let store_off = make_fresh_store();
    for (id, eng) in &engrams {
        store_off.add_vector(id, eng, "m", "1", 1_700_000_000)
            .expect("add_vector must succeed");
    }
    let results_off = store_off.find_nearest(&probe, "m", 3)
        .expect("find_nearest must succeed");

    // Run with monitoring ON.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let store_on = make_fresh_store();
    for (id, eng) in &engrams {
        store_on.add_vector(id, eng, "m", "1", 1_700_000_000)
            .expect("add_vector must succeed");
    }
    let results_on = store_on.find_nearest(&probe, "m", 3)
        .expect("find_nearest must succeed");

    assert_eq!(results_off.len(), results_on.len(),
        "find_nearest must return same count with monitoring off and on");
    for i in 0..results_off.len() {
        assert_eq!(results_off[i].item_id, results_on[i].item_id,
            "result[{}].item_id must match", i);
        assert_eq!(results_off[i].distance, results_on[i].distance,
            "result[{}].distance must match", i);
    }

    assert!(sink.count() > 0,
        "at least one metric must be emitted when monitoring is enabled");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// add_vector + get_vector round-trip is byte-identical regardless of
/// monitoring state.
#[test]
fn add_vector_get_vector_round_trip_unchanged_by_telemetry() {
    if !in_child("add_vector_get_vector_round_trip_unchanged_by_telemetry") { return; }
    let _guard = global_lock();
    let expected = test_engram();

    // With monitoring OFF.
    Intellectus::set_enabled(false);
    let store_off = make_fresh_store();
    store_off.add_vector("d1", &expected, "m", "1", 1_700_000_000)
        .expect("add_vector must succeed");
    let fetched_off = store_off.get_vector("d1", "m")
        .expect("get_vector must succeed")
        .expect("get_vector must return Some");

    // With monitoring ON.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let store_on = make_fresh_store();
    store_on.add_vector("d1", &expected, "m", "1", 1_700_000_000)
        .expect("add_vector must succeed");
    let fetched_on = store_on.get_vector("d1", "m")
        .expect("get_vector must succeed")
        .expect("get_vector must return Some");

    assert_eq!(fetched_off, expected, "get_vector must return exact engram with monitoring off");
    assert_eq!(fetched_on, expected, "get_vector must return exact engram with monitoring on");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
