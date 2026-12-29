// codechi:test rit
//! Structured import: room placement from path_components and frontmatter.

use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID;
use vault_kit::drawer_mapping::resolve_drawer_node_names;
use vault_kit::DrawerMapping;

use super::support::{import_structured, open_one, structured_note, NOW};

/// Multi-level path_components maps to the full joined room path.
#[test]
fn structured_import_hierarchy_as_full_room_path() {
    let (mut coord, handle) = open_one();
    let note = structured_note();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    import_structured(&mapping, &note, &mut coord, &handle);

    // The note has path_components = ["projects", "alpha"] and no frontmatter room.
    // The drawer room must be "projects/alpha", not just "alpha".
    let drawers = coord
        .recall(
            &handle,
            locus_kit::filter::RecallFrame {
                filter_chain: vec![locus_kit::filter::Filter::Unconfirmed],
                hydration_level: locus_kit::filter::HydrationLevel::Structured,
                limit: Some(100),
                ordering: locus_kit::filter::Ordering::ByEventTimeDesc,
                as_of: None,
                trace_limit: None,
            },
            NOW,
        )
        .expect("recall");
    assert_eq!(drawers.len(), 1, "exactly one drawer must be created");
    let drawer = &drawers[0];
    let node_names = resolve_drawer_node_names(&coord, &handle, &drawers);
    let (_, room) = node_names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
    assert_eq!(
        room, "projects/alpha",
        "multi-level path_components must produce full room path, not just the leaf 'alpha'"
    );
}

/// Frontmatter `room` wins over path_components for room placement
/// (round-trip identity).
#[test]
fn frontmatter_room_wins_over_path_components() {
    let (mut coord, handle) = open_one();
    let mut note = structured_note();
    // Insert an explicit room frontmatter key.
    note.frontmatter.insert("room".to_string(), "explicit-room".to_string());
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    import_structured(&mapping, &note, &mut coord, &handle);

    let drawers = coord
        .recall(
            &handle,
            locus_kit::filter::RecallFrame {
                filter_chain: vec![locus_kit::filter::Filter::Unconfirmed],
                hydration_level: locus_kit::filter::HydrationLevel::Structured,
                limit: Some(100),
                ordering: locus_kit::filter::Ordering::ByEventTimeDesc,
                as_of: None,
                trace_limit: None,
            },
            NOW,
        )
        .expect("recall");
    assert_eq!(drawers.len(), 1);
    let node_names = resolve_drawer_node_names(&coord, &handle, &drawers);
    let (_, room) = node_names.get(&drawers[0].parent_node_id).cloned().unwrap_or_default();
    assert_eq!(
        room, "explicit-room",
        "frontmatter room must override path_components"
    );
}

/// A single-component path_components uses the component as the room
/// (a single component is its own room).
#[test]
fn single_component_path_uses_leaf_as_room() {
    let (mut coord, handle) = open_one();
    let mut note = structured_note();
    note.path_components = vec!["inbox".to_string()]; // single component
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    import_structured(&mapping, &note, &mut coord, &handle);

    let drawers = coord
        .recall(
            &handle,
            locus_kit::filter::RecallFrame {
                filter_chain: vec![locus_kit::filter::Filter::Unconfirmed],
                hydration_level: locus_kit::filter::HydrationLevel::Structured,
                limit: Some(100),
                ordering: locus_kit::filter::Ordering::ByEventTimeDesc,
                as_of: None,
                trace_limit: None,
            },
            NOW,
        )
        .expect("recall");
    assert_eq!(drawers.len(), 1);
    let node_names = resolve_drawer_node_names(&coord, &handle, &drawers);
    let (_, room) = node_names.get(&drawers[0].parent_node_id).cloned().unwrap_or_default();
    assert_eq!(
        room, "inbox",
        "single-component path_components must use that component as room"
    );
}
