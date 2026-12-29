// codechi:test zit
//! `all_active_tunnels` (retirement and lifecycle filtering) and `active_tunnels_from_sources`.
use super::*;

#[test]
fn all_active_tunnels_excludes_retired() {
    let store = open_store();
    store.add_tunnel(&dreamed_tunnel("td-retire")).unwrap();
    store.add_tunnel(&declared_tunnel("td-active")).unwrap();

    store.retire_tunnel("td-retire", "bilby", NOW).unwrap();

    let active = store.all_active_tunnels().unwrap();
    assert_eq!(active.len(), 1, "retired tunnel must be excluded from all_active_tunnels");
    assert_eq!(active[0].id, "td-active");
}

#[test]
fn active_tunnels_from_sources_reads_only_the_named_sources_in_filed_order() {
    let store = open_store();
    let mut a1 = declared_tunnel("ta-1");
    a1.source_drawer_id = Some("d-a".to_string());
    a1.target_drawer_id = Some("x-1".to_string());
    let mut a2 = declared_tunnel("ta-2");
    a2.source_drawer_id = Some("d-a".to_string());
    a2.target_drawer_id = Some("x-2".to_string());
    a2.filed_at = NOW + 10;
    let mut b1 = declared_tunnel("tb-1");
    b1.source_drawer_id = Some("d-b".to_string());
    b1.target_drawer_id = Some("x-3".to_string());
    let mut retired = dreamed_tunnel("ta-retired");
    retired.source_drawer_id = Some("d-a".to_string());
    retired.target_drawer_id = Some("x-4".to_string());
    for t in [&a2, &a1, &b1, &retired] {
        store.add_tunnel(t).unwrap();
    }
    store.retire_tunnel("ta-retired", "bilby", NOW).unwrap();

    let read = store
        .active_tunnels_from_sources(&["d-a".to_string(), "d-missing".to_string()])
        .unwrap();
    let ids: Vec<&str> = read.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, vec!["ta-1", "ta-2"], "only d-a's active tunnels, filed_at ascending");
    assert!(store.active_tunnels_from_sources(&[]).unwrap().is_empty());
}

#[test]
fn all_active_tunnels_returns_all_when_none_retired() {
    let store = open_store();
    store.add_tunnel(&dreamed_tunnel("td-1")).unwrap();
    store.add_tunnel(&declared_tunnel("td-2")).unwrap();

    let active = store.all_active_tunnels().unwrap();
    assert_eq!(active.len(), 2);
}

// -----------------------------------------------------------------
// Lifecycle enforcement in all_active_tunnels (FIND4)
// -----------------------------------------------------------------

#[test]
fn all_active_tunnels_excludes_proposed_lifecycle() {
    let store = open_store();
    store.add_tunnel(&tunnel_with_lifecycle("lc-active", crate::tunnel_operational::TunnelLifecycle::Active)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-proposed", crate::tunnel_operational::TunnelLifecycle::Proposed)).unwrap();

    let active = store.all_active_tunnels().unwrap();
    assert_eq!(active.len(), 1, "all_active_tunnels must exclude proposed-lifecycle tunnels");
    assert_eq!(active[0].id, "lc-active");
}

#[test]
fn all_active_tunnels_excludes_withdrawn_lifecycle() {
    let store = open_store();
    store.add_tunnel(&tunnel_with_lifecycle("lc-active-2", crate::tunnel_operational::TunnelLifecycle::Active)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-withdrawn", crate::tunnel_operational::TunnelLifecycle::Withdrawn)).unwrap();

    let active = store.all_active_tunnels().unwrap();
    assert_eq!(active.len(), 1, "all_active_tunnels must exclude withdrawn-lifecycle tunnels");
    assert_eq!(active[0].id, "lc-active-2");
}

#[test]
fn all_active_tunnels_excludes_superseded_lifecycle() {
    let store = open_store();
    store.add_tunnel(&tunnel_with_lifecycle("lc-active-3", crate::tunnel_operational::TunnelLifecycle::Active)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-superseded", crate::tunnel_operational::TunnelLifecycle::Superseded)).unwrap();

    let active = store.all_active_tunnels().unwrap();
    assert_eq!(active.len(), 1, "all_active_tunnels must exclude superseded-lifecycle tunnels");
    assert_eq!(active[0].id, "lc-active-3");
}
