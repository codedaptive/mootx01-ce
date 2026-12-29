// codechi:test zit
use super::*;
use super::test_support::*;

/// R-258 item 3 control: an ordinary cascade's supersedes tunnel keeps the new drawer's actor and filed time.
#[test]
fn cascade_supersedes_tunnel_keeps_successor_actor_and_filed_at() {
    run_backends(|sqlite| {
        let e = estate_fixture(sqlite);
        let old = captured(&e.estate, "cascade predecessor");
        set_state(&*e.base, &old, State::Active);
        // The successor carries its own filed_at (T1 = NOW + 1_000); the call's now (T2 = NOW + 2_000) differs,
        // so a cascade that stamped `now` onto its supersedes tunnel would file it at T2 and fail below.
        let filed_at = NOW + 1_000;
        let mut successor = Drawer::new(Uuid::new_v4().to_string(), "cascade successor", old.parent_node_id.clone(),
            "successor-author", filed_at, "test-model-v1");
        successor.udc_code = old.udc_code.clone();
        let mut request = crate::drawer_store::CaptureRequest::new(successor);
        request.prior_id = Some(old.id.clone());
        request.lineage_id = Some(old.lineage_id);
        e.store.add_drawer_with_metadata(&request, NOW + 2_000).unwrap();
        let supersedes: Vec<Tunnel> = e.store.all_tunnels().unwrap().into_iter()
            .filter(|t| t.kind == TunnelKind::Supersedes && t.target_drawer_id.as_deref() == Some(old.id.as_str()))
            .collect();
        match supersedes.as_slice() {
            [tunnel] => {
                assert_eq!(tunnel.added_by, "successor-author", "tunnel actor must be the successor's");
                assert_eq!(tunnel.filed_at, filed_at, "tunnel filed_at must be the successor's (T1), not the call's now (T2)");
            }
            other => panic!("expected one supersedes tunnel to the predecessor, found {}", other.len()),
        }
    });
}

/// R-222: the prior's supersede row carries the fold-in reason, the fold-in actor and the fold-in tick.
#[test]
fn fold_in_supersede_audit_carries_fold_in_reason_actor_and_now() {
    run_backends(|sqlite| {
        const T1: i64 = NOW + 1_000;
        const T2: i64 = NOW + 2_000;
        let lineage = Uuid::parse_str("1A2B3C4D-5E6F-4A7B-8C9D-0E1F2A3B4C5D").unwrap();
        let mut f = fixture_with_lineage(sqlite, State::Active, lineage);
        f.v2.added_by = "v2-author".into();
        f.v2.filed_at = T1;
        let ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        f.store.fold_in_transactionally(&f.v2, &f.prior.id, &ids, "fold-caller", T2)
            .expect("fold-in must file");
        let expected_reason = "fold-in reconsolidation, vague lineage 1A2B3C4D-5E6F-4A7B-8C9D-0E1F2A3B4C5D";
        let mut violations = Vec::new();
        let prior_events = f.store.audit_events_for_row(&f.prior.id).unwrap();
        match prior_events.iter().find(|e| e.verb == "supersede") {
            None => violations.push(format!("no supersede row on prior (verbs present: {:?})",
                prior_events.iter().map(|e| e.verb.as_str()).collect::<Vec<_>>())),
            Some(e) => {
                if e.reason.as_deref() != Some(expected_reason) {
                    violations.push(format!("supersede reason: actual={:?}, expected={:?}",
                        e.reason, expected_reason));
                }
                if e.actor != "fold-caller" {
                    violations.push(format!("supersede actor: actual={:?}, expected=\"fold-caller\"", e.actor));
                }
                if e.hlc.physical_time != T2 {
                    violations.push(format!("supersede tick: actual={}, expected={T2}", e.hlc.physical_time));
                }
            }
        }
        match f.store.audit_events_for_row(&f.v2.id).unwrap().first() {
            None => violations.push("no genesis audit row on v2".to_string()),
            Some(e) => {
                if e.hlc.physical_time != T2 {
                    violations.push(format!("v2 genesis tick: actual={}, expected={T2}", e.hlc.physical_time));
                }
                if e.actor != "v2-author" {
                    violations.push(format!("v2 genesis actor: actual={:?}, expected=\"v2-author\"", e.actor));
                }
            }
        }
        let supersedes: Vec<Tunnel> = f.store.all_tunnels().unwrap().into_iter()
            .filter(|t| t.kind == TunnelKind::Supersedes && t.target_drawer_id.as_deref() == Some(f.prior.id.as_str()))
            .collect();
        match supersedes.as_slice() {
            [tunnel] => {
                if tunnel.added_by != "fold-caller" {
                    violations.push(format!("supersedes tunnel actor: actual={:?}, expected=\"fold-caller\"", tunnel.added_by));
                }
                if tunnel.filed_at != T2 {
                    violations.push(format!("supersedes tunnel filed_at: actual={}, expected={T2}", tunnel.filed_at));
                }
            }
            other => violations.push(format!("expected one supersedes tunnel to the prior, found {}", other.len())),
        }
        assert!(violations.is_empty(), "fold-in audit parity: {}", violations.join("; "));
    });
}

/// A named fold-in retires the active vague sibling as well as its accepted
/// prior, using the call's provenance even when v2 carries different metadata.
#[test]
fn fold_in_supersedes_lineage_sibling() {
    run_backends(|sqlite| {
        let lineage = Uuid::parse_str("2B3C4D5E-6F7A-4B8C-9D0E-1F2A3B4C5D6E").unwrap();
        let mut f = fixture_with_lineage(sqlite, State::Accepted, lineage);
        let mut sibling = drawer("active vague sibling");
        sibling.lineage_id = f.prior.lineage_id;
        sibling.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        f.store.add_drawer(&sibling, NOW + 500).unwrap();
        f.v2.added_by = "v2-author".into();
        f.v2.filed_at = NOW + 1_000;
        let call_now = NOW + 2_000;
        let ids: Vec<_> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        f.store.fold_in_transactionally(&f.v2, &f.prior.id, &ids, "fold-caller", call_now).unwrap();
        let expected_reason = "fold-in reconsolidation, vague lineage 2B3C4D5E-6F7A-4B8C-9D0E-1F2A3B4C5D6E";
        for old in [&f.prior, &sibling] {
            assert_eq!(f.store.get_drawer(&old.id).unwrap().unwrap().state(), State::Superseded);
            let events = f.store.audit_events_for_row(&old.id).unwrap();
            let flips: Vec<_> = events.iter().filter(|e| e.verb == "supersede").collect();
            assert_eq!(flips.len(), 1);
            assert!(flips[0].reason.as_deref().unwrap().starts_with("fold-in reconsolidation, vague lineage "));
            assert_eq!(flips[0].reason.as_deref(), Some(expected_reason));
            assert_eq!(flips[0].actor, "fold-caller");
            assert_eq!(flips[0].hlc.physical_time, call_now);
        }
        let genesis = f.store.audit_events_for_row(&f.v2.id).unwrap();
        assert_eq!(genesis.len(), 1);
        assert_eq!(genesis[0].verb, "capture");
        assert_eq!(genesis[0].actor, "v2-author");
        assert_eq!(genesis[0].hlc.physical_time, call_now);
        let tunnels = f.store.active_tunnels_touching(&[TunnelKind::Supersedes], &[f.v2.id.clone()],
            crate::tunnel::TunnelReadDirection::Outgoing).unwrap();
        assert_eq!(tunnels.len(), 2);
        for old in [&f.prior, &sibling] {
            let tunnel = tunnels.iter().find(|t| t.id == format!("supersedes:{}:{}", f.v2.id, old.id)).unwrap();
            assert_eq!(tunnel.source_drawer_id.as_deref(), Some(f.v2.id.as_str()));
            assert_eq!(tunnel.target_drawer_id.as_deref(), Some(old.id.as_str()));
            assert_eq!(tunnel.added_by, "fold-caller");
            assert_eq!(tunnel.filed_at, call_now);
        }
    });
}
