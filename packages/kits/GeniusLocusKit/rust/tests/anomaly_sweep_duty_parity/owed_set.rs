// codechi:test rit
// The split prepare/score/settle phases pay what the inline batch pays, and
// the owed set is kept between batches.

use genius_locus_kit::brain::duty_queue::DutyKind;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{capture, provision, COHORT, NOW, OUTLIER, ROOM, WING};
use queuekit::{HLC, JobId, StreamId};

/// The resident scores rooms with the coordinator lock released: the batch
/// is three phases, and the middle one (`anomaly_sweep_score`) takes only
/// the work the prepare phase handed out, never the coordinator. Proves the
/// split form pays exactly what the inline batch pays: the same rooms
/// scored, the same outlier flagged, the same debt settled to zero. Twin of
/// the Swift resident's detached `scoreRoom` loop.
#[test]
fn anomaly_sweep_split_phases_pay_the_same_as_the_inline_batch() {
    let (coord, handle) = provision();
    for content in COHORT {
        capture(&coord, &handle, content);
    }
    let outlier = capture(&coord, &handle, OUTLIER);
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed");
    assert!(owed.iter().any(|c| c.wing == WING && c.room == ROOM), "{owed:?}");

    let work = coord.anomaly_sweep_prepare(&handle, owed.len(), NOW).expect("prepare");
    assert_eq!(work.containers, owed, "prepare hands out exactly the owed containers");
    // Nothing here touches `coord`: the scoring runs on the cloned estate.
    let scored = genius_locus_kit::brain::anomaly_flag_sweep::anomaly_sweep_score(&work, NOW).expect("score");
    assert_eq!(scored, owed, "every prepared container is scored, in order");
    assert_eq!(coord.anomaly_sweep_settle(&handle, &scored, NOW).expect("settle"), owed.len());

    let estate = coord.estate_for(&handle).expect("estate");
    let flagged: Vec<String> = estate
        .drawers_in_wing_room(WING, ROOM)
        .expect("room")
        .into_iter()
        .filter(|d| d.is_anomalous())
        .map(|d| d.id)
        .collect();
    assert_eq!(flagged, vec![outlier], "the split form flags the same outlier as the batch");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW).expect("debt"), 0, "settle clears the debt");
}

/// The owed set is kept between batches: a partial batch leaves the
/// remainder in order without another listing, a write into a scored
/// container puts it back once, and a write that lands between prepare and
/// settle leaves the container owed. Twin of Swift
/// `anomalyDutyKeepsOwedSetBetweenBatches`.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn anomaly_duty_keeps_owed_set_between_batches() {
    let (coord, handle) = provision();
    let capture_in = |content: &str, room: &str| {
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"),
            "anomaly-duty", "test-embed-v1");
        coord.capture(&handle, frame, NOW).expect("capture");
    };
    // Three rooms seeded and every first scoring paid: nothing owed.
    for room in ["alpha", "beta", "gamma"] {
        for content in COHORT.iter().take(3) {
            capture_in(content, room);
        }
    }
    let first = coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed");
    coord.run_anomaly_sweep_batch(&handle, first.len(), NOW).expect("batch");
    assert!(coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed").is_empty());

    // One write per room owes exactly the three containers.
    for room in ["alpha", "beta", "gamma"] {
        capture_in(COHORT[3], room);
    }
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW + 1_000).expect("owed").expect("listed");
    let rooms: std::collections::BTreeSet<&str> = owed.iter().map(|c| c.room.as_str()).collect();
    assert_eq!((owed.len(), rooms), (3, ["alpha", "beta", "gamma"].into_iter().collect()), "{owed:?}");

    // A batch of one scores the first owed container; the remainder stays
    // owed, in order, without another listing.
    assert_eq!(coord.run_anomaly_sweep_batch(&handle, 1, NOW + 1_000).expect("batch"), 1);
    let remaining = coord.anomaly_sweep_owed_containers(&handle, NOW + 1_000).expect("owed").expect("listed");
    assert_eq!(remaining, owed[1..].to_vec());
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW + 1_000).expect("debt"), 2);

    // Two writes into the scored container put it back, once, at the end.
    let scored = owed[0].clone();
    capture_in(COHORT[4], &scored.room);
    capture_in(OUTLIER, &scored.room);
    let mut expected = owed[1..].to_vec();
    expected.push(scored.clone());
    assert_eq!(coord.anomaly_sweep_owed_containers(&handle, NOW + 2_000).expect("owed").expect("listed"), expected);

    // A write that lands while a container is being scored (between
    // prepare and settle) leaves it owed after settle.
    let work = coord.anomaly_sweep_prepare(&handle, 1, NOW + 2_000).expect("prepare");
    assert_eq!(work.containers, vec![owed[1].clone()]);
    capture_in(COHORT[3], &owed[1].room);
    let done = genius_locus_kit::brain::anomaly_flag_sweep::anomaly_sweep_score(&work, NOW + 2_000).expect("score");
    assert_eq!(coord.anomaly_sweep_settle(&handle, &done, NOW + 2_000).expect("settle"), 1);
    let after = coord.anomaly_sweep_owed_containers(&handle, NOW + 3_000).expect("owed").expect("listed");
    assert!(after.contains(&owed[1]), "the write during scoring keeps the container owed: {after:?}");

    // Paying everything empties the set.
    assert_eq!(coord.run_anomaly_sweep_batch(&handle, 8, NOW + 3_000).expect("batch"), 3);
    assert!(coord.anomaly_sweep_owed_containers(&handle, NOW + 4_000).expect("owed").expect("listed").is_empty());
}

#[test]
fn anomaly_sweep_score_error_leaves_scored_containers_owed() {
    let (coord, handle) = provision();
    let initial = coord.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    coord.run_anomaly_sweep_batch(&handle, initial.len(), NOW).unwrap();
    for room in ["alpha", "beta"] {
        for &content in COHORT.iter().take(3) {
            let frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"),
                "anomaly-duty", "test-embed-v1");
            coord.capture(&handle, frame, NOW).unwrap();
        }
    }
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    assert_eq!(owed.len(), 2);
    let work = coord.anomaly_sweep_prepare(&handle, 2, NOW).unwrap();
    assert_eq!(work.containers, owed);
    let id = JobId(owed[1].node_id.to_lowercase());
    let stream = StreamId("anomaly-sweep-checkpoints".into());
    let previous = work.checkpoints.read(&id, &stream).unwrap();
    assert!(work.checkpoints.compare_and_swap(&id, &stream, previous.as_deref(), b"not-json",
        HLC { physical_time: NOW, logical_count: 0, node_id: 0 }).unwrap());
    match coord.run_anomaly_sweep_batch(&handle, 2, NOW).unwrap_err() {
        genius_locus_kit::coordinator::GeniusLocusKitError::UnderlyingEstateFailure { reason } =>
            assert!(reason.contains("line 1 column"), "{reason}"),
        other => panic!("unexpected error: {other:?}"),
    }
    assert_eq!(work.checkpoints.read(&id, &stream).unwrap().as_deref(), Some(b"not-json".as_slice()));
    let first = work.checkpoints.read(&JobId(owed[0].node_id.to_lowercase()), &stream).unwrap().unwrap();
    let roster: serde_json::Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(roster["dirty"], false);
    let after = coord.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    assert!(after.contains(&owed[0]));
}
