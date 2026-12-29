//! Shared setup for the drain checkpoint tests: the stub span encoder, the
//! fixed clock, the registry-opened SQLite estate and the encode-stream drain.

use std::sync::Arc;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::scratch;
use scratch::ScratchDir;

/// A four-dimensional encoder whose vectors depend only on span length.
struct StubEncoder { spec: EncoderModelSpec }
impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _t: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0, 0.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|s| { let mut v = vec![0.0; 4]; v[s.len() % 4] = 1.0; v }).collect())
    }
}

pub(super) const NOW: i64 = 1_800_000_000_000;

/// A SQLite estate opened through the product registry, holding `drawers`
/// captured drawers, with the span encoder provisioned and a stub registered.
pub(super) fn open_estate(drawers: usize) -> (ScratchDir, EstateRegistry) {
    let dir = ScratchDir::new("drain-checkpoint");
    let estate_path = dir.join("estate.sqlite");
    let registry = EstateRegistry::new_sqlite_with(&estate_path.display().to_string(), "drain-checkpoint", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext()).unwrap();
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    for start in (0..drawers).step_by(512) {
        let frames = (start..(start + 512).min(drawers)).map(|i| {
            let mut frame = CaptureFrame::new(&format!("drain drawer {i} harbour ferry tide crossing lantern orchard"),
                CaptureChannel::Typed, &format!("room-{}", i % 10), LatticeAnchor::udc("000"), "drain", "deterministic");
            frame.wing = Some("bench".into());
            frame
        }).collect();
        coord.capture_batch(&handle, frames, NOW).unwrap();
    }
    // The captures queued Corpus ingest work its own worker pays on its own
    // connections; let it finish so the logs below hold only the duty drain's
    // writes.
    coord.await_encode_drain(&handle).unwrap();
    coord.provision_embedding_provider(&handle, "encoder").unwrap();
    coord.register_span_encoder(&handle, Arc::new(StubEncoder { spec: EncoderModelSpec {
        model_id: "drain-w4".into(), model_version: "1".into(), dim: 4, query_prefix: String::new(),
        doc_prefix: String::new(), pooling: Pooling::Mean, tokenizer_hash: "drain".into(), window_words: 60,
        overlap_divisor: 2, max_spans: 8, max_sequence: 512 } }));
    drop(coord);
    (dir, registry)
}

pub(super) fn encode_all(coord: &mut genius_locus_kit::EstateCoordinator, handle: &genius_locus_kit::EstateHandle) {
    coord.enqueue_missing_drawers(handle, None, NOW).unwrap();
    if let Some(corpus) = coord.corpus_for(handle) {
        corpus.await_ingest_drain_within(std::time::Duration::from_secs(180)).unwrap();
    }
    coord.await_encode_drain(handle).unwrap();
}
