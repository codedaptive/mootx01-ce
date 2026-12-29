use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::duty_stream_support::{open, NOW};
use crate::scratch::ScratchDir;
use crate::span_encoder_lane_guard_support::span_debt;
use crate::span_encoder_lane_support::ScriptedSpanEncoder;

#[test]
fn span_write_yields_to_search() {
    let scratch = ScratchDir::new("span-write-search");
    let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    coord.wire_glk_substores(&handle, storage, vec![EmbeddingModelConfig::Deterministic], NOW).unwrap();
    let mut needle = String::new();
    for i in 0..20 {
        let content = if i == 0 { "uniquewombat garden".to_string() } else { format!("ordinary garden {i}") };
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "room", LatticeAnchor::udc("000"),
            "span-write-search", "test-v1");
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        if i == 0 { needle = drawer.id; }
    }
    assert_eq!(span_debt(&coord, &handle), 20);
    let store = coord.vector_store_for(&handle).unwrap();
    let encoder = ScriptedSpanEncoder::live();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_span_write_chunk_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 2 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let first = coord.run_span_encode_batch_with(&handle, Some(&encoder), &store, 20, NOW).unwrap();
    assert_eq!(calls.get(), 2);
    assert_eq!(first, 8);
    assert!(coord.foreground_gate().is_busy());
    assert_eq!(span_debt(&coord, &handle), 12);
    let frame = RecallFrame::new(vec![Filter::Unconfirmed, Filter::ContentMatches("uniquewombat".into())]);
    let found = coord.recall(&handle, frame, NOW).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, needle);
    assert!(coord.foreground_gate().is_busy());
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_span_write_chunk_probe(None);
    let second = coord.run_span_encode_batch_with(&handle, Some(&encoder), &store, 20, NOW).unwrap();
    assert_eq!(second, 12);
    assert_eq!(span_debt(&coord, &handle), 0);
    coord.close(&handle).unwrap();
}
