use super::{QueueBackend, QueueKit};
use intellectus_lib::{Intellectus, NoOpSink, RecentWindowSink, StatSample};
use std::sync::{Arc, Mutex};

static TELEMETRY_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn captured_from<B: QueueBackend>(
    tag: &str,
    kit: QueueKit<B>,
    body: impl FnOnce(&QueueKit<B>),
) -> Vec<(String, f64, f64)> {
    let _guard = TELEMETRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let sink = Arc::new(RecentWindowSink::new(4096, None));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    kit.set_estate_tag(tag);
    body(&kit);
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    sink.snapshot()
        .into_iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, value, tags, ts }
                if tags.get("estate").map(String::as_str) == Some(tag) =>
            {
                Some((name, value, ts))
            }
            _ => None,
        })
        .collect()
}

pub(super) fn emission_times(samples: &[(String, f64, f64)]) -> Vec<f64> {
    samples
        .iter()
        .filter(|(name, _, _)| name == "queue.drain_count")
        .map(|(_, _, ts)| *ts)
        .collect()
}
