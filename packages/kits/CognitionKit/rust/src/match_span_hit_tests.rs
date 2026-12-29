// codechi:test rit
use std::collections::HashMap;

use genius_locus_kit::recall::{RecallHit, RecallScoreVector};
use genius_locus_kit::signal_read::{
    SignalKind, SignalReadCoverage, SignalReadItem, SignalReadReceipt, SignalReadResult,
    SignalScope, SignalSelector,
};
use genius_locus_kit::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;

use crate::room_resolution::{pool_then_dated_span_hits, precise_matches, signal_matches, span_hits_by_id};

fn span(id: &str, index: u32, start: usize, end: usize) -> SpanRerankHit {
    SpanRerankHit {
        item_id: id.into(), best_span_index: index, best_span_start: start,
        best_span_end: end, cosine: 0.75, bm25_rank: 1, content_version: "v1".into(),
    }
}

fn hit(id: &str, span_hit: Option<SpanRerankHit>) -> RecallHit {
    let mut drawer = Drawer::new(id, format!("content {id}"), "parent", "test", 100, "model");
    drawer.event_time = 1234;
    RecallHit {
        id: id.into(), drawer: Some(drawer), sources: vec![],
        score: RecallScoreVector::locus(0.5), explanation: vec![], span_hit,
    }
}

#[test]
fn precise_projection_preserves_spans_and_nil() {
    let hits = vec![
        hit("one", Some(span("one", 1, 3, 7))),
        hit("two", Some(span("two", 2, 8, 13))),
        hit("three", None),
    ];
    let names = HashMap::from([("parent".into(), ("wing".into(), "Room".into()))]);
    let matches = precise_matches(&hits, &names);
    assert_eq!(matches.len(), 3);
    assert_eq!(matches.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["one", "two", "three"]);
    assert_eq!(matches[0].room, "Room");
    assert_eq!(matches[0].content, "content one");
    assert_eq!(matches[0].score, 0.5);
    assert_eq!(matches[0].event_time, Some(1234));
    assert_eq!(matches[0].span_hit, Some(span("one", 1, 3, 7)));
    assert_eq!(matches[1].span_hit, Some(span("two", 2, 8, 13)));
    assert_eq!(matches[2].span_hit, None);
}

#[test]
fn signal_projection_has_no_span() {
    let selector = SignalSelector { kind: SignalKind::Dense, model: "model".into(), scope: SignalScope::Estate };
    let mut result = SignalReadResult {
        result_kind: "sources".into(),
        items: vec![SignalReadItem {
            id: "one".into(), room: "parent".into(), content: "signal text".into(),
            score: 0.5, container: None, topic: None,
        }],
        read_receipt: SignalReadReceipt {
            requested_signal: selector, applied_signal: None, resolved_model_id: None,
            representation: None, generation: None, scope_generations: None,
            scope: SignalScope::Estate, candidate_origin: "selected_signal".into(),
            coverage: SignalReadCoverage { eligible: None, indexed: None, returned: 1, complete: None },
            availability: "available".into(), reason: None, fallback: "none".into(),
            elapsed_milliseconds: 0.0, actual_budget: 1,
        },
    };
    let names = HashMap::from([("parent".into(), ("wing".into(), "Room".into()))]);
    let matches = signal_matches(&result, &names);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].id, "one");
    assert_eq!(matches[0].room, "Room");
    assert_eq!(matches[0].content, "signal text");
    assert_eq!(matches[0].score, 0.5);
    assert_eq!(matches[0].event_time, None);
    assert_eq!(matches[0].span_hit, None);
    result.result_kind = "terms".into();
    assert!(signal_matches(&result, &names).is_empty());
}

#[test]
fn withheld_row_has_no_span() {
    let mut withheld = hit("one", Some(span("one", 1, 3, 7)));
    withheld.drawer = None;
    let matches = precise_matches(&[withheld.clone()], &HashMap::new());
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].id, "one");
    assert_eq!(matches[0].room, "");
    assert_eq!(matches[0].content, "");
    assert_eq!(matches[0].event_time, None);
    assert_eq!(matches[0].span_hit, None);
    assert!(span_hits_by_id([&withheld]).is_empty());
}

#[test]
fn span_hits_by_id_first_hit_wins() {
    let hits = [
        hit("one", Some(span("one", 1, 3, 7))),
        hit("one", Some(span("one", 2, 8, 13))),
        hit("two", None),
    ];
    let spans = span_hits_by_id(&hits);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans.get("one"), Some(&span("one", 1, 3, 7)));
    assert!(!spans.contains_key("two"));
}

#[test]
fn span_hits_by_id_skips_hit_without_span() {
    let mut withheld = hit("two", Some(span("two", 4, 18, 23)));
    withheld.drawer = None;
    let hits = [
        hit("one", None),
        hit("one", Some(span("one", 1, 3, 7))),
        hit("one", Some(span("one", 2, 8, 13))),
        withheld,
        hit("two", Some(span("two", 3, 14, 17))),
    ];
    let spans = span_hits_by_id(&hits);
    assert_eq!(spans.len(), 2);
    assert_eq!(spans.get("one"), Some(&span("one", 1, 3, 7)));
    assert_eq!(spans.get("two"), Some(&span("two", 3, 14, 17)));
}

#[test]
fn temporal_dated_grab_fills_pool_hit_without_span() {
    let pool = [
        hit("one", None),
        hit("two", Some(span("two", 1, 3, 7))),
    ];
    let dated = [
        hit("one", Some(span("one", 2, 8, 13))),
        hit("two", Some(span("two", 3, 14, 17))),
        hit("three", Some(span("three", 4, 18, 23))),
    ];
    let spans = pool_then_dated_span_hits(&pool, &dated);
    assert_eq!(spans.len(), 3);
    assert_eq!(spans.get("one"), Some(&span("one", 2, 8, 13)));
    assert_eq!(spans.get("two"), Some(&span("two", 1, 3, 7)));
    assert_eq!(spans.get("three"), Some(&span("three", 4, 18, 23)));
}
