// codechi:test rit
//! R-139: `moot_synthesize` runs at the dispatch instant.
//!
//! The dispatcher stamps each `tools/call` with `bench_clock_now()` and the
//! access surface threads that instant through `execute_synthesize`, the
//! orchestration service and `SelectedOrchestrationLower::synthesize` into
//! CognitionKit's grounded synthesis. The observable use of that instant is the
//! `cognitionkit.recipe.run` start metric, whose `ts` is the instant in epoch
//! seconds.
//!
//! The bench clock is pinned through `MOOT_BENCH_EPOCH_NOW`, which is read once
//! into a process-global `OnceLock`, and every call advances a process-global
//! counter by 1000 ms. The test re-executes itself in a fresh child, sets the
//! variable before its first dispatch, and runs no other test in that child to
//! advance the counter or replace the telemetry sink.

use std::sync::{Arc, Mutex};

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};

/// The pinned dispatch base: 2026-10-05T17:22:30Z.
const PINNED_ISO: &str = "2026-10-05T17:22:30Z";
const PINNED_MILLIS: i64 = 1_791_220_950_000;

/// Records every sample the Intellectus singleton delivers.
struct CapturingSink { samples: Mutex<Vec<StatSample>> }

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap_or_else(|poison| poison.into_inner()).push(sample);
    }
}

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

/// The `ts` of every grounded-synthesis recipe-start sample, in arrival order.
fn synthesis_start_stamps(sink: &CapturingSink) -> Vec<f64> {
    sink.samples
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, tags, ts, .. }
                if name == "cognitionkit.recipe.run"
                    && tags.get("recipe").map(String::as_str) == Some("grounded_synthesis")
                    && tags.get("status").map(String::as_str) == Some("start") =>
            {
                Some(*ts)
            }
            _ => None,
        })
        .collect()
}

/// Two `moot_synthesize` calls through the dispatcher stamp their recipe runs
/// with the first and second pinned dispatch instants: the base, then the base
/// plus the bench clock's one-second step. A provider that read the wall clock
/// would stamp today's time instead. Twin of Swift `synthesizeStampsPinnedNow`
/// (`Tests/AriaResidentTests/DispatchNowPinTests.swift`), which reads the instant
/// on NeuronKit `neuronkit.recall.candidate_count` samples; this test reads it on
/// the `cognitionkit.recipe.run` start `ts`, because Rust grounded synthesis
/// calls GeniusLocusKit recall rather than NeuronKit `hybrid_recall` (K-155).
#[test]
fn synthesize_stamps_pinned_now() {
    // Every tools/call reads the bench clock OnceLock; every report site reads the Intellectus sink and gate.
    if crate::reexec::run_in_child() {
        return;
    }

    // Set before the first `bench_clock_now()` in this process, which is the
    // first dispatch below; no other test runs in this child.
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PINNED_ISO);

    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None);
    let sink = Arc::new(CapturingSink { samples: Mutex::new(Vec::new()) });
    Intellectus::install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    Intellectus::set_enabled(true);

    let first = call(&dispatcher, "moot_synthesize", serde_json::json!({}));
    let second = call(&dispatcher, "moot_synthesize", serde_json::json!({}));

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));

    assert!(first.get("error").is_none(), "first synthesize must not raise a transport error: {first}");
    assert!(second.get("error").is_none(), "second synthesize must not raise a transport error: {second}");
    let expected = vec![PINNED_MILLIS as f64 / 1000.0, (PINNED_MILLIS + 1_000) as f64 / 1000.0];
    assert_eq!(
        synthesis_start_stamps(&sink),
        expected,
        "each recipe run must be stamped with its call's dispatch instant in epoch seconds"
    );
}
