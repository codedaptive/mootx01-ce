use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use aria_mcp::dispatcher::Dispatcher;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use genius_locus_kit::{brain::duty_queue::{drain_duty_split, DutyKind, DutyLimits}, EstateCoordinator, EstatePreferenceKey, EstatePreferenceValue};
use queuekit::QueueBackend;
use serving_lib::{JsonValue, JSONRPCRequest};

use crate::dream_refusal_support::{open_estate, StubExtractor, NOW};

struct Encoder {
    spec: EncoderModelSpec,
    block: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
    calls: AtomicUsize,
    block_at: usize,
}

impl Encoder {
    fn new(block: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>, block_at: usize) -> Self {
        Self {
            spec: EncoderModelSpec {
                model_id: "drain-w4".into(), model_version: "1".into(), dim: 4,
                query_prefix: String::new(), doc_prefix: String::new(), pooling: Pooling::Mean,
                tokenizer_hash: "drain".into(), window_words: 4, overlap_divisor: 2,
                max_spans: 8, max_sequence: 512,
            },
            block: Mutex::new(block),
            calls: AtomicUsize::new(0),
            block_at,
        }
    }
}

impl SpanEncoder for Encoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == self.block_at {
            if let Some((entered, release)) = self.block.lock().unwrap().take() {
                let _ = entered.send(());
                let _ = release.recv();
            }
        }
        Ok(vec![vec![1.0, 0.0, 0.0, 0.0]; spans.len()])
    }
}

#[test]
fn recall_does_not_wait_on_drain() {
    let mut failed = Vec::new();
    for (name, tool, block_at) in [("fact search", "moot_fact_search", 0), ("memory search between groups", "moot_memory_search", 1)] {
        if std::panic::catch_unwind(|| {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    let coord = Arc::clone(&registry.coord);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let gate = {
        let mut locked = coord.lock().unwrap();
        locked.install_span_encoder_for_testing(&handle, Arc::new(Encoder::new(Some((entered_tx, release_rx)), block_at)));
        locked.provision_encoder_batch(&handle, 5).unwrap();
        assert!(locked.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap());
        locked.foreground_gate()
    };
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);
    let worker_coord = Arc::clone(&coord);
    let worker_gate = gate.clone();
    let worker = thread::spawn(move || drain_duty_split(&worker_coord, &worker_gate, &handle, DutyKind::SpanEncode, NOW, |_, _| ()));
    entered_rx.recv_timeout(Duration::from_secs(30)).expect("encoder entered");
    let (reply_tx, reply_rx) = mpsc::channel();
    let recall = thread::spawn(move || {
        let request = JSONRPCRequest::decode(&JsonValue::try_from(serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": tool, "arguments": {"query": "harbour"}}
        })).unwrap()).unwrap();
        let response: serde_json::Value = serde_json::from_slice(&dispatcher.handle(&request).encoded()).unwrap();
        let busy = EstateCoordinator::take_foreground_busy_at_kg_fact_read();
        let _ = reply_tx.send((response, busy));
    });
    let response = reply_rx.recv_timeout(Duration::from_secs(30));
    let _ = release_tx.send(());
    let worker_result = worker.join().unwrap();
    recall.join().unwrap();
    let (response, busy) = response.expect("recall answered while encoder was blocked");
    assert!(response.get("error").is_none(), "{response}");
    assert_ne!(response.pointer("/result/isError"), Some(&serde_json::json!(true)), "{response}");
    if tool == "moot_fact_search" { assert_eq!(busy, Some(true)); }
    let (report, ()) = worker_result.unwrap().unwrap();
    assert_eq!(report.units_paid, 5);
    assert!(report.jobs_run > 0);
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn drain_returns_early_while_gate_busy() {
    let (_dir, registry, queue) = open_estate();
    let handle = registry.default.handle;
    let gate = {
        let mut coord = registry.coord.lock().unwrap();
        coord.install_span_encoder_for_testing(&handle, Arc::new(Encoder::new(None, 0)));
        assert!(coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap());
        coord.foreground_gate()
    };
    let stream = DutyKind::SpanEncode.stream_id();
    let pending = queue.pending_count_for_stream(&stream).unwrap();
    assert!(pending > 0);
    let ticket = gate.enter();
    let (yielded, ()) = drain_duty_split(&registry.coord, &gate, &handle, DutyKind::SpanEncode, NOW, |_, _| ()).unwrap().unwrap();
    assert_eq!(yielded.jobs_run, 0);
    assert_eq!(queue.pending_count_for_stream(&stream).unwrap(), pending);
    drop(ticket);
    let (paid, ()) = drain_duty_split(&registry.coord, &gate, &handle, DutyKind::SpanEncode, NOW, |_, _| ()).unwrap().unwrap();
    assert!(paid.jobs_run > 0);
}

#[test]
fn fact_cycle_gives_way_while_gate_busy() {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    let calls = Arc::new(AtomicUsize::new(0));
    let extractor: Arc<dyn fact_extraction_kit::contract::FactExtractor> =
        Arc::new(StubExtractor::new("stub-model", false, Arc::clone(&calls)));
    let (gate, before) = {
        let mut coord = registry.coord.lock().unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0).unwrap();
        coord.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
        coord.activate_fact_extractor(Arc::clone(&extractor), "stub-provider:stub-model:stub-v1", &handle).unwrap();
        let debt = coord.duty_debt_at(&handle, DutyKind::FactExtraction, 1_700_000_000_000).unwrap();
        assert!(debt > 0);
        (coord.foreground_gate(), debt)
    };
    let cycle = aria_mcp::runtime::activate_and_build_extraction_cycle(extractor, &registry.coord, handle).unwrap();
    let ticket = gate.clone().enter();
    assert_eq!(cycle(), Ok(0));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::FactExtraction, 1_700_000_000_000).unwrap(), before);
    drop(ticket);
    assert!(cycle().unwrap() > 0);
    assert!(calls.load(Ordering::SeqCst) > 0);
}

#[test]
fn anomaly_sweep_gives_way_while_gate_busy() {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    let (gate, before) = {
        let mut coord = registry.coord.lock().unwrap();
        coord.configure_duty_limits(&handle, DutyLimits { anomaly_sweep_chests: 1, ..DutyLimits::default() });
        let debt = coord.duty_debt_at(&handle, DutyKind::AnomalySweep, 1_700_000_000_000).unwrap();
        assert!(debt >= 2);
        (coord.foreground_gate(), debt)
    };
    let mut last_remaining = None;
    let ticket = gate.clone().enter();
    assert_eq!(aria_mcp::estate_host::anomaly_sweep_pass(&registry.coord, &handle, &mut last_remaining), Ok(()));
    assert_eq!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::AnomalySweep, 1_700_000_000_000).unwrap(), before);
    drop(ticket);
    assert_eq!(aria_mcp::estate_host::anomaly_sweep_pass(&registry.coord, &handle, &mut last_remaining), Ok(()));
    assert_eq!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::AnomalySweep, 1_700_000_000_000).unwrap(), before - 1);
}
