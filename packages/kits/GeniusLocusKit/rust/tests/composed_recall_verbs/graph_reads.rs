// codechi:test rit
//! The graph-read verbs: chain_walk, bound_rows and tunnels_among, and the
//! stale-handle refusal they share.

use genius_locus_kit::composed_recall_operators::CHAIN_WALK_CEILING;
use genius_locus_kit::coordinator::VerbDispatchError;
use locus_kit::filter::Filter;
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use super::fixture::{load, BoundRow};
use super::support::{direction, kinds, open, seed};

#[test]
fn chain_walk_breadth_first_sorted_steps_anchors_excluded_ceiling() {
    let s = seed(false, false);
    for c in &s.fixture.verbs.chain_walk {
        let out = s
            .coord
            .chain_walk(&s.handle, &s.fixture.ids(&c.anchors), &kinds(&c.kinds), direction(&c.direction), c.depth, c.ceiling)
            .expect(&c.name);
        let keys: Vec<String> = out.iter().map(|id| s.fixture.key(id)).collect();
        assert_eq!(keys, c.expected, "{}", c.name);
    }
}

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn bound_rows_admitted_in_id_order_with_wing_and_room() {
    let s = seed(false, false);
    for c in &s.fixture.verbs.bound_rows {
        let filter = match (c.filter.event_before, c.filter.event_after) {
            (Some(b), _) => Filter::EventBefore(s.fixture.time(b)),
            (None, Some(a)) => Filter::EventAfter(s.fixture.time(a)),
            _ => panic!("{}: no filter", c.name),
        };
        let out = s.coord.bound_rows(&s.handle, &s.fixture.ids(&c.ids), &filter).expect(&c.name);
        let observed: Vec<BoundRow> = out
            .iter()
            .map(|r| BoundRow {
                key: s.fixture.key(&r.id),
                // bound_rows returns the event time in epoch seconds.
                offset: r.event_time - s.fixture.base_time,
                wing: r.wing.clone(),
                room: r.room.clone(),
            })
            .collect();
        assert_eq!(observed, c.expected, "{}", c.name);
    }
}

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn tunnels_among_both_ends_in_the_set() {
    let s = seed(false, false);
    for c in &s.fixture.verbs.tunnels_among {
        let out = s.coord.tunnels_among(&s.handle, &s.fixture.ids(&c.ids), &kinds(&c.kinds)).expect(&c.name);
        let ids: Vec<String> = out.iter().map(|t| t.id.clone()).collect();
        assert_eq!(ids, c.expected, "{}", c.name);
    }
}

#[test]
fn a_stale_handle_is_refused() {
    // Handle validation precedes row reads, so no fixture rows are needed.
    let (mut coord, handle, _) = open(load().time(0));
    coord.close(&handle).expect("close");
    let walk = coord.chain_walk(&handle, &["x".to_string()], &[TunnelKind::Parent], TunnelReadDirection::Incoming, 1, CHAIN_WALK_CEILING);
    assert!(matches!(walk, Err(VerbDispatchError::EstateNotOpen { .. })), "{walk:?}");
    let bound = coord.bound_rows(&handle, &[], &Filter::CurrentlyBelieve);
    assert!(matches!(bound, Err(VerbDispatchError::EstateNotOpen { .. })), "{bound:?}");
}
