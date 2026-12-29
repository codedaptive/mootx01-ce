// codechi:test rit
//! The v2 projection redacts by LocusKit's fail-closed provenance decode, and distilled
//! recall does not restore a filtered raw body.

use std::sync::Arc;

use aria_mcp::v2::recall_lens::*;
use serving_lib::JsonValue;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::{
    drawer::Drawer,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    provenance::Sensitivity,
};

use super::support::{arguments, settings_limits};

#[test]
fn v2_projection_fails_closed_on_raw_provenance_sensitivity() {
    fn drawer(raw: i64) -> Drawer {
        let mut drawer = Drawer::new("row", "private body", "room", "test", 0, "test");
        drawer.provenance = raw << 30;
        drawer.subject = Some("private subject".to_owned());
        drawer.ssc_facts = Some("private facts".to_owned());
        drawer
    }
    for raw in [0, 16] {
        let row = v2_candidate_from_drawer(&drawer(raw));
        assert_eq!(row.subject.as_deref(), Some("private subject"));
        assert_eq!(row.best_span.as_deref(), Some("private body"));
    }
    for (raw, marker) in [
        (32, "[sensitivity: restricted — content redacted]"),
        (48, "[sensitivity: secret — content access requires explicit grant]"),
    ] {
        let row = v2_candidate_from_drawer(&drawer(raw));
        assert_eq!(row.subject.as_deref(), Some(marker));
        assert!(row.best_span.is_none() && row.ssc_facts.is_none() && row.distilled.is_none() && row.representation.is_none());
        assert!(row.content.is_none() && row.extents.is_none() && row.exemplars.is_none());
    }
    // An undeclared raw decodes to Secret and gets exactly the secret treatment.
    let unknown = v2_candidate_from_drawer(&drawer(63));
    assert_eq!(
        unknown.subject.as_deref(),
        Some("[sensitivity: secret — content access requires explicit grant]")
    );
    assert!(unknown.best_span.is_none() && unknown.ssc_facts.is_none() && unknown.distilled.is_none() && unknown.representation.is_none());
    assert!(unknown.content.is_none() && unknown.extents.is_none() && unknown.exemplars.is_none());
}

#[test]
fn execute_distilled_recall_does_not_restore_filtered_raw_body() {
    // Epoch milliseconds: the Drawer capture and recall clock.
    const NOW: i64 = 1_700_000_000_000;
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator
        .open(store, OwnerCredentials::new("v2-recall-lens-test"), 0, i64::MAX)
        .expect("open estate");
    coordinator.seed_default_wings(&handle, NOW).expect("seed wings");
    let mut frame = CaptureFrame::new(
        "private-distilled-probe body must not be returned",
        CaptureChannel::Typed,
        "notes",
        LatticeAnchor::udc("0"),
        "v2-recall-lens-test",
        "test-v1",
    );
    frame.provenance_sensitivity = Sensitivity::Restricted;
    let id = coordinator.capture(&handle, frame, NOW).expect("capture").id;
    let request = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallDistilled,
        &arguments([("query", JsonValue::String("private-distilled-probe".to_owned()))]),
    )
    .expect("request");

    let data = execute_distilled_recall(&coordinator, &handle, &request, NOW + 1_000, &settings_limits())
        .expect("distilled recall");
    let row = data.results.iter()
        .find(|row| row["id"].as_str() == Some(id.as_str()))
        .expect("restricted row");
    assert_eq!(row["subject"].as_str(), Some("[sensitivity: restricted — content redacted]"));
    assert!(row.get("distilled").is_none(), "result leaked distilled body: {row}");
    assert!(row.get("representation").is_none(), "result leaked representation: {row}");
}
