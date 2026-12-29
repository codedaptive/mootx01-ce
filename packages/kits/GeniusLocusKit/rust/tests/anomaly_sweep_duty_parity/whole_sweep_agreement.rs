// codechi:test rit
// The duty's flags match the whole-estate sweep's: on a fresh estate that
// converges without relisting rooms, and after a write that follows a whole
// sweep.

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{capture, provision, COHORT, NOW, OUTLIER, ROOM};

/// A fresh estate's sweep pays down in about owed / batch batches: the first owed read lists the
/// tree once (and starts the audit cursor at the head instead of folding the whole capture
/// history), every later read answers from the retained set with no room listing, and a scored
/// container is not owed again. The flags it leaves are the whole-estate sweep's. Twin of Swift
/// `AnomalyFlagSweepTests.freshEstateSweepConvergesWithoutRelisting`.
#[test]
// slow: one room beyond duty_limits.anomaly_sweep_chests forces multiple batches; each room needs the cohort and its outlier for the whole-sweep comparison.
fn a_fresh_estate_sweep_converges_without_relisting_rooms() {
    let (mut coord, handle) = provision();
    // One room beyond the shipping batch forces a second batch, without
    // seeding rooms that add no new cursor or convergence boundary.
    let rooms = coord.duty_limits(&handle).anomaly_sweep_chests + 1;
    for room in 0..rooms {
        for content in COHORT.iter().chain(std::iter::once(&OUTLIER)) {
            let frame = CaptureFrame::new(*content, CaptureChannel::Typed, format!("cohort-{room}"),
                LatticeAnchor::udc("000"), "anomaly-duty", "test-embed-v1");
            coord.estate_for(&handle).unwrap().capture(frame, NOW).expect("capture");
        }
    }
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW + 10_000).expect("owed").expect("listed").len();
    // The cursor starts at the head, the instant before the first read, not at the last capture
    // the history fold would have walked to.
    let cursor = coord.centroid_checkpoint_store_for_tests(&handle).unwrap()
        .read(&queuekit::JobId("cursor".into()), &queuekit::StreamId("anomaly-sweep-checkpoints".into())).unwrap()
        .map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).unwrap());
    assert_eq!(cursor.as_ref().and_then(|c| c["physical_time"].as_i64().or(c["physicalTime"].as_i64())), Some(NOW + 9_999), "{cursor:?}");
    assert!(owed >= rooms, "every never-scored room is owed: {owed}");
    let listed = coord.anomaly_sweep_room_listings();
    let room_count = coord.estate_for(&handle).unwrap().room_level_fingerprints().unwrap().len();
    assert_eq!(listed, room_count, "the first read lists each room once (the tree walk), and folds no capture history");
    let batch = coord.duty_limits(&handle).anomaly_sweep_chests;
    let mut batches = 0;
    loop {
        coord.enqueue_duty(&handle, DutyKind::AnomalySweep, NOW + 10_000).expect("enqueue");
        let report = coord.drain_duty(&handle, DutyKind::AnomalySweep, NOW + 10_000).expect("drain");
        batches += 1;
        if report.remaining_debt == 0 || batches > owed { break; }
    }
    assert!(batches <= owed.div_ceil(batch) + 1, "{batches} batches for {owed} owed at {batch} a batch");
    assert_eq!(coord.anomaly_sweep_room_listings(), listed, "no batch re-listed a room");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW + 10_000).expect("debt"), 0);

    let flags = |coord: &EstateCoordinator| -> Vec<(String, bool)> {
        let mut out: Vec<(String, bool)> = coord.estate_for(&handle).unwrap().all_drawers().unwrap()
            .into_iter().map(|d| (d.id.clone(), d.is_anomalous())).collect();
        out.sort();
        out
    };
    let swept = flags(&coord);
    assert_eq!(swept.iter().filter(|(_, a)| *a).count(), rooms, "one outlier flagged per room");
    coord.anomaly_flag_sweep(&handle, 2.0, NOW + 20_000).expect("whole sweep");
    assert_eq!(flags(&coord), swept, "the duty's flags are the whole-estate sweep's");
}

/// The whole-estate sweep writes every container's roster row clean and no audit cursor. A write
/// after it is visible only in the audit history (the listing owes dirty and unscored containers,
/// not clean ones), so the duty's first owed read folds that history instead of starting its
/// cursor at the head: the room the write touched is owed, and the duty leaves the flags the
/// whole-estate sweep would. Twin of Swift
/// `AnomalyFlagSweepTests.aWriteAfterAWholeSweepIsOwed`.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_write_after_a_whole_sweep_is_owed_by_the_duty() {
    let (mut coord, handle) = provision();
    for content in COHORT {
        capture(&coord, &handle, content);
    }
    coord.anomaly_flag_sweep(&handle, 2.0, NOW + 1_000).expect("whole sweep");
    let outlier = capture(&coord, &handle, OUTLIER);
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW + 10_000).expect("owed").expect("listed");
    assert!(owed.iter().any(|c| c.room == ROOM), "the room the capture touched is owed: {owed:?}");
    loop {
        coord.enqueue_duty(&handle, DutyKind::AnomalySweep, NOW + 10_000).expect("enqueue");
        let report = coord.drain_duty(&handle, DutyKind::AnomalySweep, NOW + 10_000).expect("drain");
        if report.remaining_debt == 0 || report.units_paid == 0 { break; }
    }
    let flagged = |coord: &EstateCoordinator| -> Vec<(String, bool)> {
        let mut out: Vec<(String, bool)> = coord.estate_for(&handle).unwrap().all_drawers().unwrap()
            .into_iter().map(|d| (d.id.clone(), d.is_anomalous())).collect();
        out.sort();
        out
    };
    let swept = flagged(&coord);
    assert!(swept.iter().any(|(id, anomalous)| *id == outlier && *anomalous), "the duty flagged the outlier: {swept:?}");
    coord.anomaly_flag_sweep(&handle, 2.0, NOW + 20_000).expect("whole sweep");
    assert_eq!(flagged(&coord), swept, "the duty's flags are the whole-estate sweep's");
}
