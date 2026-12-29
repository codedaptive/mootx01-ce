use super::node_tree_support::{capture, current, open, rebin};
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

#[test]
fn chest_resolves_to_wing_and_room() {
    let (coordinator, handle) = open();
    let drawer = capture(&coordinator, &handle, "W", "R", "chest held memory", Normal);
    rebin(&coordinator, &handle, "W", "R");
    let chest = current(&coordinator, &handle, &drawer).parent_node_id;
    assert_ne!(chest, drawer.parent_node_id, "rebin must put the drawer in a chest");
    let names = coordinator.try_resolve_drawer_node_names(&handle, std::slice::from_ref(&chest)).expect("resolve node names");
    assert_eq!(names.get(&chest), Some(&("W".to_string(), "R".to_string())));
}
