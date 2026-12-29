// codechi:test rit
use super::*;
use super::support::{capture_at, FILLERS, NOW, WALK_ONLY_ID, WING};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;
use uuid::Uuid;
use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::tunnel::Tunnel;

// The Swift twin is `connectedRecallFusesAnchorAndWalkRowsWithSourceTags`
// (ConnectedRecallTests.swift), which scripts the same ranks through the
// read seam; this port has none, so the estate is live and in memory.
//
// Expected order, by hand (k = 60, ranks from 1):
//   anchor lane (newest first): A = 1/61, filler 18 = 1/62, filler 17 = 1/63, ...
//   walk lane: the graph is the single tunnel A-W and only A has an edge, so
//   only A's walk runs. W is reachable only from A, so each step on W follows
//   a step on A and W's visit count never exceeds A's; a tie goes to the
//   smaller id, which is A. The walk ranking is [A, W] whatever the RNG draws.
//   fused: A = 1/61 + 1/61, filler 18 = 1/62, W = 1/62, filler 17 = 1/63.
//   Filler 18 and W tie exactly at 1/62; the id tie-break puts filler 18 first.
//   limit 4 keeps [A, filler 18, W, filler 17]: A is in both lanes, the
//   fillers only in the anchor lane, W only in the walk lane.
#[test]
fn connected_recall_fuses_anchor_and_walk_rows_with_source_tags() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100).unwrap();

    // W is refiled under the fixed id with a fresh lineage, in its own room;
    // the capture it was copied from stays, older than the window and unlinked.
    let mut walk_only = capture_at(&coord, &h, NOW, "archive", "walk-only W");
    walk_only.id = WALK_ONLY_ID.to_string();
    walk_only.lineage_id = Uuid::from_u128(0x9002);
    store.add_drawer(&walk_only, NOW).unwrap();
    let fillers: Vec<Drawer> = (0..FILLERS)
        .map(|i| capture_at(&coord, &h, NOW + 1 + i as i64, "daybook", &format!("filler {i}")))
        .collect();
    let anchor = capture_at(&coord, &h, NOW + 1 + FILLERS as i64, "ledger", "anchor A");

    let mut tunnel = Tunnel::new(
        Uuid::from_u128(0x9001).to_string(),
        WING.to_string(),
        "ledger".to_string(),
        WING.to_string(),
        "archive".to_string(),
        "bridge".to_string(),
        "alice".to_string(),
        NOW,
    );
    tunnel.source_drawer_id = Some(anchor.id.clone());
    tunnel.target_drawer_id = Some(walk_only.id.clone());
    store.add_tunnel(&tunnel).unwrap();

    let matches = run_connected_recall(
        &coord, &h, "ledger", WING, Filter::Unconfirmed, 4, CONNECTED_DEFAULT_STEPS, NOW + 1_000,
    )
    .unwrap();

    let ids: Vec<&str> = matches.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            anchor.id.as_str(),
            fillers[FILLERS - 1].id.as_str(),
            WALK_ONLY_ID,
            fillers[FILLERS - 2].id.as_str(),
        ]
    );
    let sources: Vec<&str> = matches.iter().map(|m| m.source.as_str()).collect();
    assert_eq!(sources, vec!["both", "anchor", "walk", "anchor"]);
}
