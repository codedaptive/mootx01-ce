// codechi:test rit
use super::*;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[test]
fn normalize_lookup_name_basic() {
    assert_eq!(Node::normalize_lookup_name("  My Wing  "), "my wing");
}

#[test]
fn normalize_lookup_name_collapses_whitespace() {
    assert_eq!(Node::normalize_lookup_name("foo   bar\tbaz"), "foo bar baz");
}

#[test]
fn normalize_lookup_name_empty() {
    assert_eq!(Node::normalize_lookup_name(""), "");
}

#[test]
fn node_lifecycle_accessors() {
    let hlc = HLC::new(1000, 0, 0);
    let node = Node {
        id: Uuid::new_v4(),
        parent_id: None,
        display_name: "Estate".to_string(),
        lookup_name: "estate".to_string(),
        depth: 0,
        lifecycle: 0,
        created_hlc: hlc,
        tombstoned_hlc: None,
        tombstoned_at: None,
        merkle_root: None,
        created_at: 1000,
        updated_at: 1000,
        ext: None,
    };
    assert!(node.is_active());
    assert!(!node.is_tombstoned());
}

#[test]
fn node_round_trip_equality() {
    let hlc = HLC::new(1000, 0, 0);
    let id = Uuid::new_v4();
    let node = Node {
        id,
        parent_id: Some(Uuid::new_v4()),
        display_name: "Test Wing".to_string(),
        lookup_name: "test wing".to_string(),
        depth: 1,
        lifecycle: 0,
        created_hlc: hlc,
        tombstoned_hlc: None,
        tombstoned_at: None,
        merkle_root: None,
        created_at: 1000,
        updated_at: 1000,
        ext: None,
    };
    let cloned = node.clone();
    assert_eq!(node, cloned);
}
