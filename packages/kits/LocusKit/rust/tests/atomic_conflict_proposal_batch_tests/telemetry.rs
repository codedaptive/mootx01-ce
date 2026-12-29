// codechi:test rit
//! g9: a batch's tunnel-add telemetry; the test holds the global lock.

use std::sync::{Arc, Mutex};

use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use locus_kit::drawer_store::AtomicConflictProposalBatchOutcome;

use crate::serial::global_lock;
use super::support::{BACKENDS, Fixture, NOW, edit_content, open_fixture, request};

/// The same instant in epoch seconds, the unit telemetry timestamps carry.
const NOW_SECS: f64 = 1_700_000_000.0;

fn estate_uuid_of(fixture: &Fixture) -> String {
    fixture.store.read_manifest().unwrap().estate_uuid
}

/// Restores the disabled telemetry state and the no-op sink when a test ends.
struct TelemetryReset;

impl Drop for TelemetryReset {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

/// Records every telemetry sample it receives.
struct CapturingSink(Mutex<Vec<StatSample>>);

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.0.lock().unwrap().push(sample);
    }
}

fn install_enabled_sink() -> Arc<CapturingSink> {
    let sink = Arc::new(CapturingSink(Mutex::new(Vec::new())));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    sink
}

/// The timestamps of this estate's `locuskit.tunnel.add_count` samples, in arrival order.
fn tunnel_add_timestamps(sink: &CapturingSink, estate: &str) -> Vec<f64> {
    sink.0
        .lock()
        .unwrap()
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, tags, ts, .. }
                if name.as_str() == "locuskit.tunnel.add_count" && tags.get("estate").map(String::as_str) == Some(estate) =>
            {
                Some(*ts)
            }
            _ => None,
        })
        .collect()
}

/// G9: a rolled-back batch emits nothing. A created tunnel emits once, timestamped
/// with the batch's `now`. A replay emits nothing. The single filer emits once too.
#[test]
fn g9_telemetry() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    for backend in BACKENDS {
        let stale = open_fixture(backend);
        let [a, b, c, d] = &stale.drawers;
        let stale_batch = [request(a, b, "evidence-1"), request(c, d, "evidence-1")];
        edit_content(&stale, d);
        let sink = install_enabled_sink();
        assert_eq!(
            stale.store.atomic_file_conflict_proposals(&stale_batch, NOW).unwrap(),
            AtomicConflictProposalBatchOutcome::Stale { index: 1 },
            "{backend:?}"
        );
        assert!(tunnel_add_timestamps(&sink, &estate_uuid_of(&stale)).is_empty(), "a stale batch emits nothing on {backend:?}");

        let fresh = open_fixture(backend);
        let [a, b, c, d] = &fresh.drawers;
        let sink = install_enabled_sink();
        let estate = estate_uuid_of(&fresh);
        fresh.store.atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(c, d, "evidence-1")], NOW).unwrap();
        assert_eq!(tunnel_add_timestamps(&sink, &estate), vec![NOW_SECS, NOW_SECS], "one add_count per created tunnel on {backend:?}");

        fresh.store.atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(c, d, "evidence-1")], NOW).unwrap();
        assert_eq!(tunnel_add_timestamps(&sink, &estate).len(), 2, "a replay emits nothing on {backend:?}");

        let single = open_fixture(backend);
        let [a, b, _, _] = &single.drawers;
        let sink = install_enabled_sink();
        let estate = estate_uuid_of(&single);
        single.store.atomic_file_conflict_proposal(&request(a, b, "evidence-1"), NOW).unwrap();
        assert_eq!(tunnel_add_timestamps(&sink, &estate), vec![NOW_SECS], "the single filer emits once on {backend:?}");
    }
}
