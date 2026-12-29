// codechi:test rit
use std::sync::Arc;

use aria_mcp::v2::recall_lens::*;
use serving_lib::JsonValue;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};

use super::support::arguments;

// Operation: RecallPrecise. Entry point: execute_precise_recall, with no row
// construction by hand. The fixture has subject and content deliberately
// different so the omit-when-identical branch of the projection cannot fire.
// This guards the invariant that every projected recall row carries bestSpan
// equal to the drawer's content, so a body fetch that drops the content field
// fails here.
#[test]
fn projected_precise_recall_row_carries_best_span() {
    // Epoch milliseconds: the Drawer capture and recall clock.
    const NOW: i64 = 1_700_000_000_000;
    let mut coordinator = genius_locus_kit::coordinator::EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator
        .open(store, OwnerCredentials::new("v2-projected-bestspan-test"), 0, i64::MAX)
        .expect("open estate");
    coordinator.seed_default_wings(&handle, NOW).expect("seed wings");

    // Subject and content are different so the omit-when-identical branch
    // of the projection cannot fire.
    const SUBJECT: &str = "projected-bestspan-gate: a short subject";
    const CONTENT: &str =
        "projected-bestspan-gate: the body is longer than the subject and must appear as bestSpan";
    let mut frame = CaptureFrame::new(
        CONTENT,
        CaptureChannel::Typed,
        "notes",
        LatticeAnchor::udc("0"),
        "v2-projected-bestspan-test",
        "test-v1",
    );
    frame.subject = Some(SUBJECT.to_owned());
    coordinator.capture(&handle, frame, NOW).expect("capture");

    let request = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallPrecise,
        &arguments([(
            "query",
            JsonValue::String("projected-bestspan-gate".to_owned()),
        )]),
    )
    .expect("request");

    let data =
        execute_precise_recall(&coordinator, &handle, &request, NOW + 1_000)
            .expect("precise recall");

    // The captured row must carry bestSpan equal to the full content string.
    let row = data
        .results
        .iter()
        .find(|r| r["subject"].as_str() == Some(SUBJECT))
        .expect("the captured row must appear in precise recall results");
    assert_eq!(
        row["bestSpan"].as_str(),
        Some("projected-bestspan-gate: the body is longer than the subject and must appear as bestSpan"),
        "projected recall row must carry bestSpan equal to the drawer content; got {row}"
    );
}
