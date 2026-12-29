// codechi:test rit
//! R-139: `moot_lens_bias` runs at the dispatch instant.
//!
//! The dispatcher stamps each `tools/call` with `bench_clock_now()`; the lens
//! lowering passes that instant to CognitionKit's bias recipe, which converts it
//! to epoch seconds for NeuronKit's Bradley-Terry fit. The observable use of the
//! instant is the `neuronkit.tournament.bt_update` metric, whose `ts` is that
//! instant in epoch seconds.
//!
//! The bench clock is pinned through `MOOT_BENCH_EPOCH_NOW`, which is read once
//! into a process-global `OnceLock`, and every call advances a process-global
//! counter by 1000 ms. The test re-executes itself in a fresh child and seeds
//! the estate through the coordinator rather than the dispatcher, so the
//! measured call is the child's first clock read.

use std::sync::{Arc, Mutex};

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

/// The pinned dispatch base: 2026-10-05T17:22:30Z.
const PINNED_ISO: &str = "2026-10-05T17:22:30Z";
const PINNED_MILLIS: i64 = 1_791_220_950_000;

/// The seed capture instant, a day before the pinned base.
const SEED_MILLIS: i64 = PINNED_MILLIS - 86_400_000;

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

/// The `ts` of every Bradley-Terry fit sample, in arrival order.
fn bt_update_stamps(sink: &CapturingSink) -> Vec<f64> {
    sink.samples
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, ts, .. } if name == "neuronkit.tournament.bt_update" => Some(*ts),
            _ => None,
        })
        .collect()
}

/// One `moot_lens_bias` call through the dispatcher stamps every Bradley-Terry
/// fit sample with the pinned dispatch instant in epoch seconds. A path that
/// read the wall clock would stamp today's time instead. Twin of Swift
/// `lensBiasStampsPinnedNow` (`Tests/AriaResidentTests/DispatchNowPinTests.swift`).
/// The estate holds one memory filed into a room, since an estate with no room
/// gives the fit no competitors and it emits nothing.
#[test]
fn lens_bias_stamps_pinned_now() {
    // Every tools/call reads the bench clock OnceLock; every report site reads the Intellectus sink and gate.
    if crate::reexec::run_in_child() {
        return;
    }

    // Set before the first `bench_clock_now()` in this process, which is the
    // dispatch below; the seed goes through the coordinator and reads no clock.
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PINNED_ISO);

    let registry = EstateRegistry::new_inmemory();
    {
        let frame = CaptureFrame::new(
            "heron migration survey notes",
            CaptureChannel::Typed,
            "herons",
            LatticeAnchor::udc("000"),
            "lens-bias-clock-test",
            "test-model-v1",
        );
        registry
            .coord
            .lock()
            .expect("coordinator")
            .capture(&registry.default.handle, frame, SEED_MILLIS)
            .expect("seed capture must succeed");
    }
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let sink = Arc::new(CapturingSink { samples: Mutex::new(Vec::new()) });
    Intellectus::install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    Intellectus::set_enabled(true);

    let response = call(&dispatcher, "moot_lens_bias", serde_json::json!({}));

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));

    assert!(response.get("error").is_none(), "moot_lens_bias must not raise a transport error: {response}");
    assert_eq!(
        response.pointer("/result/isError"),
        Some(&serde_json::Value::Bool(false)),
        "moot_lens_bias must succeed: {response}"
    );
    let stamps = bt_update_stamps(&sink);
    assert!(!stamps.is_empty(), "moot_lens_bias must emit at least one bt_update sample");
    let expected = PINNED_MILLIS as f64 / 1000.0;
    for ts in stamps {
        assert_eq!(ts, expected, "every bt_update sample must carry the pinned dispatch instant in epoch seconds");
    }
}
