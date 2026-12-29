//! Temporal recall's dated grab keeps, fills and adds the target's span through GLK and Synapse.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use cognition_kit::temporal_recall::{self, TemporalGrab, TemporalWindowMode};
use locus_kit::filter::Filter;

use super::support::{assert_target_span, Fixture, NOW, QUERY};

#[test]
fn temporal_dated_grab_fills_pool_hit_without_span_through_glk_and_synapse() {
    let fx = Fixture::new(true);
    let out = temporal_recall::run(&fx.coord, &fx.handle, QUERY, Filter::Unconfirmed, 2, 10,
        TemporalWindowMode::Tight, TemporalGrab::Dated, Some("2023-11-14"), Some("2023-11-14"),
        NOW + 2_000, &HashMap::new()).expect("real temporal dated recipe");
    assert_eq!(out.window_source, "explicit");
    assert_eq!(fx.source.reads.load(Ordering::SeqCst), 2, "one pool read and one dated read");
    let target = out.matches.iter().find(|m| m.id == fx.target.id).expect("dated target survives reduction");
    assert_target_span(&target.span_hit, &fx.target.id, 1);
    assert_eq!(target.content, fx.target.content);
    assert!(target.in_window);
    assert_eq!(target.pad_days, Some(0));
    let empty = out.matches.iter().find(|m| m.id == fx.no_span.id).expect("spanless dated control survives");
    assert!(empty.span_hit.is_none());
    assert!(!out.matches.iter().any(|m| m.id == fx.outside.id));
}

#[test]
fn temporal_dated_grab_keeps_pool_span_through_glk_and_synapse() {
    let fx = Fixture::new(false);
    let out = temporal_recall::run(&fx.coord, &fx.handle, QUERY, Filter::Unconfirmed, 2, 10,
        TemporalWindowMode::Tight, TemporalGrab::Dated, Some("2023-11-14"), Some("2023-11-14"),
        NOW + 2_000, &HashMap::new()).expect("real temporal dated recipe");
    assert_eq!(fx.source.reads.load(Ordering::SeqCst), 2);
    let target = out.matches.iter().find(|m| m.id == fx.target.id).expect("target in dated result");
    // Pool rank 2 and dated rank 1 distinguish the two otherwise equal hits.
    assert_target_span(&target.span_hit, &fx.target.id, 2);
}

#[test]
fn temporal_dated_grab_adds_dated_only_span_through_glk_and_synapse() {
    let fx = Fixture::new(false);
    let pool = temporal_recall::run(&fx.coord, &fx.handle, QUERY, Filter::Unconfirmed, 1, 1,
        TemporalWindowMode::Loose, TemporalGrab::Pool, None, None,
        NOW + 2_000, &HashMap::new()).expect("real one-row pool control");
    assert_eq!(pool.matches.len(), 1);
    assert_eq!(pool.matches[0].id, fx.outside.id, "target is absent from the pool, not silently already covered");
    let out = temporal_recall::run(&fx.coord, &fx.handle, QUERY, Filter::Unconfirmed, 1, 1,
        TemporalWindowMode::Tight, TemporalGrab::Dated, Some("2023-11-14"), Some("2023-11-14"),
        NOW + 2_000, &HashMap::new()).expect("real dated-only union");
    assert_eq!(out.matches.len(), 1);
    assert_eq!(out.matches[0].id, fx.target.id);
    assert_target_span(&out.matches[0].span_hit, &fx.target.id, 1);
}
