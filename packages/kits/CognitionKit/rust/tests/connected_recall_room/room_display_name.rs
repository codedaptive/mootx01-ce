// codechi:test rit
//! The room of an anchor row and of a walk row is the display name; an unknown parent node gives `""`.

use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use super::support::{capture_at, file_newer_side, find, link, open_estate, recall, NOW};

/// Anchor row: the drawer is the newest in a one-drawer estate, so it surfaces
/// on the anchor lane. Its room must be the display name "ledger", not the uuid
/// of the node that holds it.
#[test]
fn connected_recall_anchor_room_is_display_name() {
    let estate = open_estate();
    let ledger = capture_at(&estate, NOW, "ledger", "ledger reconciliation closed the March batch");

    let matches = recall(&estate, "ledger reconciliation");
    let row = find(&matches, &ledger.id);

    assert!(
        row.source == "anchor" || row.source == "both",
        "a drawer in the coarse anchor grab is an anchor row; got source {:?}",
        row.source
    );
    assert_eq!(
        row.room, "ledger",
        "anchor row must carry the room display name, not the parent node id"
    );
}

/// Walk-only row: the target is the oldest drawer, so the coarse anchor grab
/// does not return it. It is reached only through the tunnel from the anchor.
/// It sits in room "archive", which must come back as the display name
/// "archive".
#[test]
fn connected_recall_walk_only_room_is_display_name() {
    let estate = open_estate();
    let archived = capture_at(&estate, NOW, "archive", "garden furniture catalogue for the spring sale");
    let anchor = file_newer_side(&estate);
    link(&estate, 0x7001, &anchor, "ledger", &archived, "archive");

    let matches = recall(&estate, "ledger reconciliation");
    let row = find(&matches, &archived.id);

    assert_eq!(
        row.source, "walk",
        "a drawer reached only through the tunnel is a walk row"
    );
    assert_eq!(
        row.room, "archive",
        "walk row must carry the room display name, not the parent node id"
    );
}

/// Unknown node: the walk-reachable drawer's parent node id is a uuid that the
/// node store does not hold, so there is no name to report. The room must be
/// the empty string, not the raw id.
///
/// The orphan is a copy of a captured drawer, re-added under a fresh id,
/// lineage and parent node id (the same re-filing `composed_recall/support/seed.rs` uses for
/// its fixture drawers). `InMemoryDrawerStore::add_drawer` accepts any
/// non-empty parent node id. The copy keeps the oldest event instant, so the
/// coarse anchor grab does not return it either.
#[test]
fn connected_recall_unknown_parent_room_is_empty() {
    let estate = open_estate();
    let mut orphan = capture_at(&estate, NOW, "archive", "orphaned garden furniture note");
    orphan.id = Uuid::from_u128(0x8001).to_string();
    orphan.lineage_id = Uuid::from_u128(0x8002);
    orphan.parent_node_id = Uuid::from_u128(0x8003).to_string();
    estate.store.add_drawer(&orphan, NOW).unwrap();
    let anchor = file_newer_side(&estate);
    link(&estate, 0x7001, &anchor, "ledger", &orphan, "archive");

    let matches = recall(&estate, "ledger reconciliation");
    let row = find(&matches, &orphan.id);

    assert_eq!(
        row.source, "walk",
        "the orphan is reachable only through the tunnel"
    );
    assert_eq!(
        row.room, "",
        "a parent node id the node store does not hold has no display name; room must be empty"
    );
}
