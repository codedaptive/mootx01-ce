// codechi:test rit
//! The post-commit tunnel.add_count metric.
//! `CapturingSink` and `TelemetryReset` are this test's own sink fake and reset guard, so they stay here, not in support.rs.

use std::sync::{Arc, Mutex};
use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use crate::serial::global_lock;
use super::support::{NOW, BACKENDS, open, tunnel, install_observer};

/// `CapturingSink` records every sample it receives, thread-safe.
#[derive(Default)]
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    /// All metrics with the given name and estate tag.
    fn samples_for_estate(&self, name: &str, estate_tag: &str) -> Vec<StatSample> {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name: n, tags, .. } = s {
                    n == name && tags.get("estate").map(|s| s.as_str()) == Some(estate_tag)
                } else {
                    false
                }
            })
            .cloned()
            .collect()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// Restores the disabled monitoring state and the no-op sink, on success and on panic.
struct TelemetryReset;

impl Drop for TelemetryReset {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

fn install_enabled_sink() -> Arc<CapturingSink> {
    let sink = Arc::new(CapturingSink::default());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    sink
}

/// The post-commit tunnel.add_count carries the stored filed_at; a refused insert emits
/// nothing; an unretire emits nothing. Both backends.
#[test]
fn telemetry_after_commit() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    for backend in BACKENDS {
        let open = open(backend);
        let estate = open.store.read_manifest().expect("read_manifest").estate_uuid;
        let sink = install_enabled_sink();

        let mut committed = tunnel("metric-committed");
        committed.filed_at = 1_700_000_000_500;
        open.store
            .add_tunnel_audited(&committed, "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: insert refused: {e:?}"));
        match sink.samples_for_estate("locuskit.tunnel.add_count", &estate).as_slice() {
            [StatSample::Metric { ts, .. }] => {
                assert_eq!(*ts, 1_700_000_000.5, "{backend:?}: ts is the stored filed_at in seconds")
            }
            other => panic!("{backend:?}: expected one add_count after the commit, got {other:?}"),
        }

        install_observer(open.store.as_ref(), true);
        assert!(
            open.store.add_tunnel_audited(&tunnel("metric-refused"), "filer-a", NOW + 2).is_err(),
            "{backend:?}: a refused finish fails the insert"
        );
        assert_eq!(
            sink.samples_for_estate("locuskit.tunnel.add_count", &estate).len(),
            1,
            "{backend:?}: a rolled-back insert emits nothing"
        );

        install_observer(open.store.as_ref(), false);
        open.store.retire_tunnel("metric-committed", "omega", NOW + 3).unwrap();
        open.store
            .unretire_tunnel_audited("metric-committed", "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire refused: {e:?}"));
        assert_eq!(
            sink.samples_for_estate("locuskit.tunnel.add_count", &estate).len(),
            1,
            "{backend:?}: an unretire emits no add_count"
        );
    }
}
