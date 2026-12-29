// codechi:test rit
// Tests of RecallHit::span_text.

use super::{RecallHit, RecallScoreVector};
use crate::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;

fn span_hit_with_drawer() -> RecallHit {
    RecallHit {
        id: "item".into(),
        drawer: Some(Drawer::new(
            "item".to_string(),
            "the cafe\u{0301} opens",
            "test-room",
            "test-agent",
            1_700_000_000_000,
            "test-model",
        )),
        sources: vec![],
        score: RecallScoreVector::ZERO,
        explanation: vec![],
        span_hit: Some(SpanRerankHit {
            item_id: "item".into(),
            best_span_index: 0,
            best_span_start: 1,
            best_span_end: 2,
            cosine: 1.0,
            bm25_rank: 1,
            content_version: "da51c7adcff748df".into(),
        }),
    }
}

#[test]
fn span_text_returns_hydrated_span() {
    assert_eq!(span_hit_with_drawer().span_text(), Some("cafe\u{0301}"));
}

#[test]
fn span_text_rejects_out_of_bounds_hit() {
    let mut hit = span_hit_with_drawer();
    hit.span_hit.as_mut().unwrap().best_span_end = 4;
    assert_eq!(hit.span_text(), None);
}

#[test]
fn span_text_rejects_stale_hit() {
    let mut hit = span_hit_with_drawer();
    hit.span_hit.as_mut().unwrap().content_version = "629255bff90c4214".into();
    assert_eq!(hit.span_text(), None);
}

#[test]
fn span_text_without_drawer_is_none() {
    let mut hit = span_hit_with_drawer();
    hit.drawer = None;
    assert_eq!(hit.span_text(), None);
}

#[test]
fn span_text_without_span_hit_is_none() {
    let mut hit = span_hit_with_drawer();
    hit.span_hit = None;
    assert_eq!(hit.span_text(), None);
}
