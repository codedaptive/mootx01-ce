// codechi:test zit
//! `add_tunnel` and the tunnel query by source wing.
use super::*;

#[test]
fn add_tunnel_and_query_by_source_wing() {
    let store = open_store();
    let mut t = Tunnel::new(
        "t1".to_string(),
        "w".to_string(),
        "k".to_string(),
        "w".to_string(),
        "p".to_string(),
        "supplies".to_string(),
        "alice".to_string(),
        NOW,
    );
    t.source_drawer_id = Some(tid("d1"));
    store.add_tunnel(&t).unwrap();
    let from = store.tunnels_from_wing("w").unwrap();
    assert_eq!(from.len(), 1);
    let from_room = store.tunnels_from_wing_room("w", "k").unwrap();
    assert_eq!(from_room.len(), 1);
    let to = store.tunnels_to_wing("w").unwrap();
    assert_eq!(to.len(), 1);
}
