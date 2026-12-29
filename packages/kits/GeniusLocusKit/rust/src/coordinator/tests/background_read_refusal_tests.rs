use super::*;
use super::support::*;
use locus_kit::filter::Filter;
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

#[test]
fn background_reads_refuse_unavailable_estates() {
    for state in ["quiesced", "draining", "closed", "closing"] {
        let (mut coord, h) = open_one();
        match state {
            "quiesced" => coord.quiesce(&h).unwrap(),
            "draining" => { coord.mount_states.insert(h, EstateMountState::Draining); }
            "closed" => coord.close(&h).unwrap(),
            "closing" => {
                coord.close(&h).unwrap();
                coord.mount_states.insert(h, EstateMountState::Draining);
            }
            _ => unreachable!(),
        }
        let expected = if state == "quiesced" || state == "draining" {
            VerbDispatchError::EstateQuiesced { estate_uuid: h.estate_uuid }
        } else {
            VerbDispatchError::EstateNotOpen { estate_uuid: h.estate_uuid }
        };
        assert_eq!(coord.kg_facts(&h, None, None).unwrap_err(), expected, "kg_facts: {state}");
        assert_eq!(coord.active_tunnels_from(&h, "").unwrap_err(), expected, "active_tunnels_from: {state}");
        assert_eq!(coord.bound_rows(&h, &[], &Filter::CurrentlyBelieve).unwrap_err(), expected, "bound_rows: {state}");
        assert_eq!(coord.span_scores(&h, &[], "").unwrap_err(), expected, "span_scores: {state}");
        assert_eq!(coord.occupied_lineage_ids(&h, &[]).unwrap_err(), expected, "occupied_lineage_ids: {state}");
        assert_eq!(coord.drawers_carrying_lineages(&h, &[]).unwrap_err(), expected, "drawers_carrying_lineages: {state}");
    }
}

#[test]
fn sources_placement_handles_unavailable_estates() {
    for state in ["closed", "quiesced", "draining"] {
        let (mut coord, h) = open_one();
        match state {
            "closed" => coord.close(&h).unwrap(),
            "quiesced" => coord.quiesce(&h).unwrap(),
            "draining" => { coord.mount_states.insert(h, EstateMountState::Draining); }
            _ => unreachable!(),
        }
        let result = coord.sources_placement(&h, &[]);
        if state == "closed" {
            assert!(result.is_err(), "sources_placement: {state}");
        } else {
            let placement = match result {
                Ok(placement) => placement,
                Err(error) => panic!("sources_placement: {state}: {error:?}"),
            };
            assert!(placement.sources.is_empty(), "sources: {state}");
            assert!(placement.wings.is_empty(), "wings: {state}");
            assert!(placement.rooms.is_empty(), "rooms: {state}");
        }
    }
}

#[test]
fn kg_facts_returns_active_rows_in_filed_order_with_filters() {
    let (coord, h) = open_one();
    let a = coord.capture(&h, cap_frame("anchor a"), NOW).unwrap().id;
    let b = coord.capture(&h, cap_frame("anchor b"), NOW).unwrap().id;
    let second = coord.add_kg_fact(&h, "beta", "rel", "object", &a, NOW + 20).unwrap().id;
    let first = coord.add_kg_fact(&h, "alpha", "rel", "object", &a, NOW + 10).unwrap().id;
    let third = coord.add_kg_fact(&h, "alpha", "rel", "object", &b, NOW + 30).unwrap().id;
    let retired = coord.add_kg_fact(&h, "alpha", "rel", "object", &a, NOW + 40).unwrap().id;
    coord.withdraw_kg_fact(&h, &retired, "test", None, NOW + 50).unwrap();

    let cases = [
        (None, None, vec![first.clone(), second.clone(), third.clone()]),
        (None, Some(a.as_str()), vec![first.clone(), second]),
        (Some("alpha"), Some(a.as_str()), vec![first.clone()]),
        (Some("alpha"), None, vec![first, third]),
        (Some("Alpha"), None, vec![]),
    ];
    for (subject, source, expected) in cases {
        let ids: Vec<_> = coord.kg_facts(&h, subject, source).unwrap()
            .into_iter().map(|fact| fact.id).collect();
        assert_eq!(ids, expected, "subject={subject:?} source={source:?}");
    }
}

#[test]
fn active_tunnels_from_returns_only_active_outgoing_rows() {
    let (coord, h) = open_one();
    let a = coord.capture(&h, cap_frame("anchor a"), NOW).unwrap().id;
    let b = coord.capture(&h, cap_frame("anchor b"), NOW).unwrap().id;
    let c = coord.capture(&h, cap_frame("anchor c"), NOW).unwrap().id;
    let mut frame = TunnelCaptureFrame::new("wing", "edges", "wing", "edges", "supersedes", "test");
    frame.kind = TunnelKind::Supersedes;
    frame.source_drawer_id = Some(a.clone());
    frame.target_drawer_id = Some(b);
    let active = coord.capture_tunnel(&h, frame.clone(), NOW + 10).unwrap().id;
    frame.target_drawer_id = Some(c.clone());
    frame.lifecycle = TunnelLifecycle::Proposed;
    coord.capture_tunnel(&h, frame.clone(), NOW + 20).unwrap();
    frame.source_drawer_id = Some(c);
    frame.target_drawer_id = Some(a.clone());
    frame.lifecycle = TunnelLifecycle::Active;
    coord.capture_tunnel(&h, frame, NOW + 30).unwrap();

    let ids: Vec<_> = coord.active_tunnels_from(&h, &a).unwrap()
        .into_iter().map(|tunnel| tunnel.id).collect();
    assert_eq!(ids, vec![active]);
}
