// codechi:test rit
// The graph lane: a frame-excluded neighbour holds no rank, admitted
// neighbours rank in discovery order, and a same-instant tie breaks by tunnel
// id.

use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::RecallSettings;
use locus_kit::tunnel::Tunnel;

use super::support::{graph_order, open_estate, request, row, FIXTURE_ROWS, FIXTURE_TUNNELS, NOW};

#[test]
fn a_frame_excluded_graph_neighbour_holds_no_graph_rank() {
    let mut fx = open_estate("fetch-row-set-graph", &FIXTURE_ROWS, &FIXTURE_TUNNELS);
    for effort in [CrossEncoderEffort::Low, CrossEncoderEffort::High] {
        fx.coord.set_recall_settings(RecallSettings { effort: Some(effort), candidate_pick: None });
        let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
        assert!(!f.graph_score_map.contains_key(&fx.ids[10]), "{effort:?}: the excluded neighbour holds a graph rank");
        // The admitted neighbour's rank is the one it holds with no excluded
        // neighbour discovered ahead of it: the first.
        assert_eq!(f.graph_score_map.get(&fx.ids[11]).map(|(r, _)| *r), Some(0), "{effort:?}: row 11's graph rank");
        // The pool holds every lane's proposals before the caps (GENIUSLOCUSKIT_SPEC
        // § Pool ceiling): the excluded neighbour is a pool row the frame never admits.
        assert!(f.sorted_ids.contains(&fx.ids[10]), "{effort:?}: the excluded neighbour is not a pool row");
        assert!(!f.drawer_index.contains_key(&fx.ids[10]), "{effort:?}: the excluded neighbour is admitted");
        let result = fx.coord.recall_scored(&fx.handle, request(None), NOW + 1000).expect("recall");
        assert_eq!(result.lane_ranks.get(&fx.ids[11]).and_then(|r| r.get("graph")).copied(), Some(1));
        assert!(result.lane_ranks.get(&fx.ids[10]).map_or(true, |r| !r.contains_key("graph")));
    }
}

#[test]
// slow: open_estate captures row content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn the_admitted_graph_neighbours_rank_in_discovery_order() {
    // Anchor 0; neighbours 1 (older) and 2 (newer), the tunnel to the older one
    // filed first. Discovery lists 1 then 2; the frame orders newest first. The
    // rank follows discovery: 1 first.
    let rows = [row(1, "kept", None, None), row(0, "kept", None, None), row(0, "kept", None, None)];
    let fx = open_estate("fetch-row-set-graph-order", &rows, &[(0, 1), (0, 2)]);
    let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
    assert_eq!(graph_order(&f.graph_score_map), vec![fx.ids[1].clone(), fx.ids[2].clone()]);
}

#[test]
// slow: open_estate captures row content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn tunnels_filed_in_one_instant_rank_by_tunnel_id() {
    // Anchor 0 with eight tunnels filed at one instant: "tie-k" leads to row
    // k + 1, the tunnels stored from tie-7 down to tie-0. The batched read
    // sorts by filed time alone, and the in-memory store returns a tie in its
    // row-key order, the first 16 bytes of SHA-256 of the id (tie-1, tie-7,
    // tie-2, tie-5, tie-0, tie-6, tie-4, tie-3), which is neither the id order,
    // the store order nor the frame's (newest row first). The fetch breaks the
    // tie by tunnel id, so the rows rank 1 to 8.
    let mut rows = vec![row(1, "kept", None, None)];
    rows.extend((0..8).map(|_| row(0, "kept", None, None)));
    let fx = open_estate("fetch-row-set-graph-tie", &rows, &[]);
    {
        let estate = fx.coord.estate_for(&fx.handle).expect("estate");
        for k in (0..8usize).rev() {
            let id = format!("tie-{k}");
            let mut tunnel = Tunnel::new(id.clone(), "kept".into(), "kept".into(), "kept".into(), "kept".into(),
                                         format!("row-set-{id}"), "recall-fetch-row-set".into(), (NOW + 100) * 1000);
            tunnel.source_drawer_id = Some(fx.ids[0].clone());
            tunnel.target_drawer_id = Some(fx.ids[k + 1].clone());
            estate.add_tunnel(&tunnel).expect("add tunnel");
        }
    }
    let (_, f) = fx.coord.plan_and_fetch_union_best(&fx.handle, &request(None), NOW + 1000).expect("fetch");
    assert_eq!(graph_order(&f.graph_score_map), fx.ids[1..].to_vec());
}
