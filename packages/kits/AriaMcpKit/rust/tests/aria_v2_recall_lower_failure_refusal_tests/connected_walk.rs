// codechi:test rit
//! A connected-recall walk whose target row cannot be hydrated is a
//! `recall_unavailable` refusal.

use std::collections::BTreeMap;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;
use locus_kit::tunnel::Tunnel;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use serde_json::json;
use uuid::Uuid;

use super::support::{assert_recall_unavailable, call_tool};

/// Fixed clock in epoch milliseconds for drawer captures. The dispatcher's
/// recall clock is later than every capture.
const NOW: i64 = 1_700_000_000_000;

/// The clock the precondition reads run at, later than every capture.
const RECALL_NOW: i64 = NOW + 1_000;

/// Filler drawers filed between the walk target and the anchor. The coarse
/// anchor grab takes the newest `max(limit, 20)` drawers by event time, so 19
/// fillers and the anchor put the walk target, filed first, outside it.
const FILLERS: usize = 19;

/// Wing shared by every drawer and tunnel of the walk fixture; the Swift
/// twin's wing.
const WING: &str = "ops";

/// The connected-recall query, the Swift twin's.
const QUERY: &str = "quarterly reconciliation ledger";

/// A lineage value that is not UUID text: hydrating the row fails with
/// `CorruptStoredValue { column: "lineageID", .. }`.
const CORRUPT_LINEAGE: &str = "NOT-A-UUID";

/// Files `content` into `room` of wing `WING` at event instant `at`.
fn capture_at(registry: &EstateRegistry, at: i64, room: &str, content: &str) -> Drawer {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("94"),
        "alice",
        "test-v1",
    );
    frame.wing = Some(WING.to_string());
    frame.sensitivity = AdjectiveSensitivity::Normal;
    registry.default.coord.lock().expect("coordinator")
        .capture(&registry.default.handle, frame, at).expect("capture")
}

/// A full-hydration frame with one caller filter, newest first.
fn full_frame(filter: Filter, limit: usize) -> RecallFrame {
    let mut frame = RecallFrame::new(vec![filter]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;
    frame.limit = Some(limit);
    frame
}

#[test]
fn connected_recall_walk_hydration_failure_is_recall_unavailable() {
    // Bare: no vector lane and no charter drawers that could pull the walk
    // target into the anchor pool.
    let registry = EstateRegistry::new_inmemory_bare();
    let target = capture_at(&registry, NOW, "archive", "garden furniture catalogue for the spring sale");
    for i in 0..FILLERS {
        capture_at(
            &registry,
            NOW + 1 + i as i64,
            "daybook",
            &format!("daybook entry number {i} about the weekly errands"),
        );
    }
    let anchor = capture_at(
        &registry,
        NOW + 1 + FILLERS as i64,
        "ledger",
        "The quarterly reconciliation ledger closed at 4217 pounds.",
    );
    let mut tunnel = Tunnel::new(
        Uuid::from_u128(0x7001).to_string(),
        WING.to_string(),
        "ledger".to_string(),
        WING.to_string(),
        "archive".to_string(),
        "bridge".to_string(),
        "alice".to_string(),
        NOW,
    );
    tunnel.source_drawer_id = Some(anchor.id.clone());
    tunnel.target_drawer_id = Some(target.id.clone());
    registry.default.store.add_tunnel(&tunnel).expect("add tunnel anchor -> target");

    registry.default.store.storage().expect("in-memory store exposes its storage")
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(
                "lineageID".to_string(),
                TypedValue::Text(CORRUPT_LINEAGE.to_string()),
            )]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(target.id.clone())),
        )
        .expect("overwrite the walk target's lineage");

    {
        let coord = registry.default.coord.lock().expect("coordinator");
        // Precondition: the walk target is unreadable through hydration.
        let hydrate = coord.get_drawers_matching_frame(
            &registry.default.handle,
            &[target.id.clone()],
            &full_frame(Filter::Unconfirmed, 1),
        );
        assert!(hydrate.is_err(), "precondition: the corrupt walk target must be unreadable; got {hydrate:?}");
        // Precondition: the anchor window still reads, so the refusal can only
        // come from walk hydration.
        let anchors = coord
            .recall(&registry.default.handle, full_frame(Filter::Unconfirmed, 20), RECALL_NOW)
            .expect("precondition: the anchor window still recalls past the corrupt row");
        assert!(anchors.iter().any(|d| d.id == anchor.id), "precondition: the anchor must be recalled");
    }

    let dispatcher = Dispatcher::new(registry, "s197-connected", "test", "test", None);
    let response = call_tool(
        &dispatcher,
        "moot_recall_connected",
        // The Swift twin's arguments. `wing` names the tunnel side the walk
        // follows; without it the walk never reaches the corrupt target.
        json!({"query": QUERY, "wing": WING, "filter": "unconfirmed", "limit": 10}),
    );
    assert_recall_unavailable(&response);
}
