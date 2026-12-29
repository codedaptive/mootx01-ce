// codechi:test rit
// Deferred fact vectors: facts filed inside a deferral are paid in batches,
// and the ignored filing-rate bench compares inline with deferred filing.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use synapsekit::SpanVectorRow;

use super::support::{file, provision, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

/// The stub encoder, counting its `encode_spans` calls.
struct CountingEncoder { inner: StubEncoder, calls: std::sync::atomic::AtomicUsize }
impl SpanEncoder for CountingEncoder {
    fn spec(&self) -> &EncoderModelSpec { self.inner.spec() }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> { self.inner.encode_query(text) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.encode_spans(spans)
    }
}

/// Facts filed inside a deferral keep their debt until it ends, then are paid in one encoder call
/// per page, leaving exactly the rows and bit 14 inline filing leaves. Twin of Swift
/// `FactVectorLifecycleTests.deferredFactsArePaidInBatchesLikeInlineFiling`.
#[test]
fn deferred_facts_are_paid_in_batches_like_inline_filing() {
    let (mut coord, h, store, _) = provision();
    let encoder = Arc::new(CountingEncoder { inner: StubEncoder::new(), calls: Default::default() });
    coord.register_span_encoder(&h, encoder.clone());
    let pairs = [("alpha project", "the beta team"), ("gamma desk", "the alpha crew"), ("delta lab", "the epsilon group")];
    for (i, (subject, object)) in pairs.iter().enumerate() { file(&coord, &h, &format!("inline-{i}"), subject, object); }
    assert_eq!(encoder.calls.load(Ordering::SeqCst), 3, "inline filing: one encoder call per fact");

    encoder.calls.store(0, Ordering::SeqCst);
    coord.begin_deferred_fact_vectors(&h).unwrap();
    coord.begin_deferred_fact_vectors(&h).unwrap();
    for (i, (subject, object)) in pairs.iter().enumerate() { file(&coord, &h, &format!("deferred-{i}"), subject, object); }
    assert_eq!(encoder.calls.load(Ordering::SeqCst), 0, "no fact is encoded inside the deferral");
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 3);
    assert_eq!(coord.end_deferred_fact_vectors(&h, NOW).unwrap(), 0, "an inner end pays nothing");
    assert_eq!(coord.end_deferred_fact_vectors(&h, NOW).unwrap(), 3);
    assert_eq!(encoder.calls.load(Ordering::SeqCst), 1, "the three facts are paid in one encoder call");
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 0);
    for i in 0..pairs.len() {
        let (inline, deferred) = (format!("inline-{i}"), format!("deferred-{i}"));
        assert!(stored_fact(&coord, &h, &deferred).is_fact_vectors_indexed());
        let strip = |rows: Vec<SpanVectorRow>| rows.into_iter().map(|r| (r.index, r.int8, r.start_word, r.end_word)).collect::<Vec<_>>();
        assert_eq!(strip(rows(&store, &deferred, MODEL_ID)), strip(rows(&store, &inline, MODEL_ID)), "fact {i}");
    }
    // After the deferral, filing is inline again.
    file(&coord, &h, "after", "alpha", "beta");
    assert!(stored_fact(&coord, &h, "after").is_fact_vectors_indexed());
}

/// The stub encoder plus a fixed cost per `encode_spans` call, standing in for an accelerator's
/// per-dispatch latency.
struct SlowEncoder { inner: StubEncoder, call: std::time::Duration }
impl SpanEncoder for SlowEncoder {
    fn spec(&self) -> &EncoderModelSpec { self.inner.spec() }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> { self.inner.encode_query(text) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        std::thread::sleep(self.call);
        self.inner.encode_spans(spans)
    }
}

/// Fact filing rate, inline against deferred (ignored by default): N facts
/// filed one by one with an encoder that costs MOOT_FACT_BENCH_CALL_MS (default 20) per call.
///
///   MOOT_FACT_BENCH_N=2000 CARGO_TEST_ARGS="--release --features test-seams --test main \
///     fact_filing_rate -- --nocapture" make test-one DIR=packages/kits/GeniusLocusKit/rust
#[test]
#[ignore = "needs MOOT_FACT_BENCH_N set to a positive fact count"]
fn fact_filing_rate() {
    let count = std::env::var("MOOT_FACT_BENCH_N").ok().and_then(|v| v.parse::<usize>().ok()).filter(|n| *n > 0)
        .expect("needs MOOT_FACT_BENCH_N set to a positive fact count");
    let call_ms = std::env::var("MOOT_FACT_BENCH_CALL_MS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(20);
    for deferred in [false, true] {
        let (mut coord, h, _store, _) = provision();
        coord.register_span_encoder(&h, Arc::new(SlowEncoder { inner: StubEncoder::new(), call: std::time::Duration::from_millis(call_ms) }));
        let started = std::time::Instant::now();
        if deferred { coord.begin_deferred_fact_vectors(&h).unwrap(); }
        for i in 0..count { file(&coord, &h, &format!("fact-{i}"), &format!("subject {i}"), &format!("object {i}")); }
        if deferred { coord.end_deferred_fact_vectors(&h, NOW).unwrap(); }
        let seconds = started.elapsed().as_secs_f64();
        assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 0);
        println!("BENCH facts N={count} call={call_ms}ms {}: {seconds:.1} s, {} facts/min",
            if deferred { "deferred" } else { "inline" }, (count as f64 / seconds * 60.0) as i64);
    }
}
