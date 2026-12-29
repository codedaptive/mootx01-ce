// codechi:test zit
//! `all_tunnels`: every non-tombstoned tunnel, retired ones and every lifecycle state included.
use super::*;

#[test]
fn all_tunnels_returns_all_non_tombstoned() {
    let store = open_store();
    let t1 = Tunnel::new(
        "t1".to_string(), "wA".to_string(), "r1".to_string(),
        "wB".to_string(), "r2".to_string(), "link-a".to_string(),
        "test".to_string(), NOW,
    );
    let t2 = Tunnel::new(
        "t2".to_string(), "wC".to_string(), "r3".to_string(),
        "wD".to_string(), "r4".to_string(), "link-b".to_string(),
        "test".to_string(), NOW,
    );
    store.add_tunnel(&t1).unwrap();
    store.add_tunnel(&t2).unwrap();
    let all = store.all_tunnels().unwrap();
    assert_eq!(all.len(), 2);
    let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
    assert!(ids.contains(&"t1"));
    assert!(ids.contains(&"t2"));
}

#[test]
fn all_tunnels_returns_empty_for_fresh_store() {
    let store = open_store();
    let all = store.all_tunnels().unwrap();
    assert!(all.is_empty());
}

#[test]
fn all_tunnels_includes_retired_tunnels() {
    let store = open_store();
    store.add_tunnel(&dreamed_tunnel("td-r1")).unwrap();
    store.retire_tunnel("td-r1", "bilby", NOW).unwrap();

    let all = store.all_tunnels().unwrap();
    assert_eq!(all.len(), 1, "all_tunnels must include retired tunnels (full-history view)");
    assert!(all[0].is_retired());
}

#[test]
fn all_tunnels_returns_all_lifecycle_states() {
    // all_tunnels is the full-history view — must return ALL lifecycle states.
    let store = open_store();
    store.add_tunnel(&tunnel_with_lifecycle("lc-all-active", crate::tunnel_operational::TunnelLifecycle::Active)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-all-proposed", crate::tunnel_operational::TunnelLifecycle::Proposed)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-all-withdrawn", crate::tunnel_operational::TunnelLifecycle::Withdrawn)).unwrap();
    store.add_tunnel(&tunnel_with_lifecycle("lc-all-superseded", crate::tunnel_operational::TunnelLifecycle::Superseded)).unwrap();

    let all = store.all_tunnels().unwrap();
    assert_eq!(all.len(), 4, "all_tunnels must return all lifecycle states");

    let active_only = store.all_active_tunnels().unwrap();
    assert_eq!(active_only.len(), 1, "all_active_tunnels must return only lifecycle==active tunnels");
}
