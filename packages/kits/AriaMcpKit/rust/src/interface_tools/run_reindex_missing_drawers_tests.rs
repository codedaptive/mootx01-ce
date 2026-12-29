// codechi:test zit
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use genius_locus_kit::intake::MissingDrawersReport;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::run_reindex_missing_drawers::run_reindex_missing_drawers;

#[allow(dead_code)]
#[path = "../../tests/support/fact_pass_fixtures.rs"]
mod fixtures;
use fixtures::{provision, NOW};

fn frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "reindex-marker-tests",
        LatticeAnchor::udc("000"),
        "reindex-marker-tests",
        "test-model-v1",
    )
}

fn sweep_with_rival(rival_queues_during_the_sweep: bool) -> (usize, Vec<String>) {
    let (mut coord, handle, _store, _vectors) = provision();
    let ids: HashSet<String> = coord
        .capture_batch(&handle, vec![frame("orchard record one"), frame("orchard record two")], NOW)
        .unwrap()
        .into_iter()
        .map(|drawer| drawer.id)
        .collect();
    let rival = move |coord: &mut EstateCoordinator| {
        assert_eq!(
            coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(),
            MissingDrawersReport { enqueued: 2, missing: 2 }
        );
    };
    if rival_queues_during_the_sweep {
        coord.set_reindex_pass_start_hook_for_tests(rival);
    } else {
        rival(&mut coord);
    }

    let coord = Arc::new(Mutex::new(coord));
    let enqueued =
        run_reindex_missing_drawers(&coord, &handle, NOW, false, None, Some(Duration::from_secs(10))).unwrap();
    let marker_reasons = coord
        .lock()
        .unwrap()
        .audit_events(&handle, None, 1_000)
        .unwrap()
        .into_iter()
        .filter(|event| event.verb == "reindexComplete")
        .map(|event| event.reason.unwrap_or_default())
        .collect();
    (enqueued, marker_reasons)
}

#[test]
fn the_reindex_marker_follows_the_missing_count() {
    let mut failures = Vec::new();
    for (row, rival_queues_during_the_sweep, expected_markers) in [
        ("two missing, a rival queued both during the sweep", true, 1),
        ("none missing, both queued before the sweep", false, 0),
    ] {
        let (enqueued, reasons) = sweep_with_rival(rival_queues_during_the_sweep);
        if enqueued != 0 {
            failures.push(format!("{row}: enqueued {enqueued}, expected 0"));
        }
        if reasons.len() != expected_markers {
            failures.push(format!("{row}: {} markers, expected {expected_markers}", reasons.len()));
        }
        if !reasons.iter().all(|reason| reason.ends_with(" rows=0")) {
            failures.push(format!("{row}: marker reasons {reasons:?}, expected rows=0"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
