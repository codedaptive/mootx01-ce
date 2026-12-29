// codechi:test zit
// topology_default_view_tests.rs — TopologyDefaultView (the known views "b" and "a", the fallback "b")
// and the manager's refusal of an unknown view, from the contract: resolve gives the stored
// id when known, else "b"; an unknown id is refused with "unknown topology view" and nothing
// changes.

use moot_mgr::manager::{ManagerError, MootManager};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::topology_default_view::TopologyDefaultView;

#[test]
fn topology_default_view_known_views() {
    assert_eq!(TopologyDefaultView::VIEWS, &["b", "a"]);
    assert_eq!(TopologyDefaultView::FALLBACK, "b");
}

#[test]
fn topology_default_view_is_known() {
    let rows = [
        ("b", true),
        ("a", true),
        ("B", false),
        ("A", false),
        ("", false),
        (" b", false),
        ("zz", false),
    ];
    for (id, expected) in rows {
        assert_eq!(TopologyDefaultView::is_known(id), expected, "{id:?}");
    }
}

#[test]
fn topology_default_view_resolve() {
    let rows = [
        (Some("b"), "b"),
        (Some("a"), "a"),
        (Some("zz"), "b"),
        (Some("A"), "b"),
        (Some(""), "b"),
        (None, "b"),
    ];
    for (stored, expected) in rows {
        assert_eq!(TopologyDefaultView::resolve(stored), expected, "{stored:?}");
    }
}

/// The refusal writes nothing, so the manager needs no store or sidecar.
#[test]
fn set_topology_default_view_refuses_unknown() {
    let mut manager = MootManager::new(ManagerConfig::new("/nonexistent/stats.sqlite", 604_800, 3600));
    for id in ["zz", "", "B"] {
        let refused = manager.set_topology_default_view(id);
        assert_eq!(refused, Err(ManagerError::UnknownTopologyView), "{id:?}");
        assert_eq!(refused.unwrap_err().to_string(), "unknown topology view");
        assert_eq!(manager.topology_default_view(), "b");
    }
}
