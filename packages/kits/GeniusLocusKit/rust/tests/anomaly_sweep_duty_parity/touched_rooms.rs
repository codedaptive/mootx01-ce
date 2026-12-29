// codechi:test rit
// A room is owed a scoring until scored, and again only after a write
// touches it; a cross-room move owes both rooms.

use genius_locus_kit::brain::duty_queue::DutyKind;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{capture, provision, COHORT, NOW, OUTLIER, ROOM, WING};

#[test]
fn anomaly_duty_scores_only_touched_rooms() {
    let (coord, handle) = provision();
    for content in COHORT {
        capture(&coord, &handle, content);
    }
    let outlier = capture(&coord, &handle, OUTLIER);

    // Never scored: the room is owed.
    let owed_before = coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed");
    assert!(owed_before.iter().any(|c| c.wing == WING && c.room == ROOM), "{owed_before:?}");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW).expect("debt"), owed_before.len());

    // One batch wide enough for every owed room scores them all and flags the outlier.
    let scored = coord.run_anomaly_sweep_batch(&handle, owed_before.len(), NOW).expect("batch");
    assert_eq!(scored, owed_before.len());
    let estate = coord.estate_for(&handle).expect("estate");
    let flagged: Vec<String> = estate
        .drawers_in_wing_room(WING, ROOM)
        .expect("room")
        .into_iter()
        .filter(|d| d.is_anomalous())
        .map(|d| d.id)
        .collect();
    assert_eq!(flagged, vec![outlier]);

    // Scored and untouched: nothing owed.
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW).expect("debt"), 0);

    // A write into the room makes exactly that room owed again.
    capture(&coord, &handle, COHORT[0]);
    let owed_after = coord.anomaly_sweep_owed_containers(&handle, NOW + 1).expect("owed").expect("listed");
    assert_eq!(owed_after.len(), 1);
    assert_eq!((owed_after[0].wing.as_str(), owed_after[0].room.as_str()), (WING, ROOM));
}

/// F4: a reanchor that moves a drawer to another room owes BOTH rooms a
/// rescoring — the room it joined (visible to the audit-fold, which resolves
/// a touched row's CURRENT parent at fold time) and the room it left (only
/// recoverable at the `reanchor_at` call site, since a pure room move leaves
/// `LatticeAnchor` — the only before/after state the audit event itself
/// carries — byte-identical). Before the fix, only the destination room was
/// ever owed; the source room's cohort silently went unscored after every
/// member it used to influence was gone. Swift has no twin of this case.
///
/// The destination room is seeded with a capture before the move (matching
/// the Swift fixture's workaround): `room_level_fingerprints` only lists a
/// room once something has been captured into it, so a never-captured room
/// cannot appear in the owed list regardless of this fix.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn anomaly_duty_owes_both_rooms_after_a_cross_room_move() {
    const DEST_ROOM: &str = "test-cohort-dest";
    let (coord, handle) = provision();
    for content in COHORT {
        capture(&coord, &handle, content);
    }
    let moved = capture(&coord, &handle, OUTLIER);

    // Seed the destination room so it is a known (already-scored) room, then
    // settle every current debt so the assertion below observes ONLY the
    // dirtying the move itself causes.
    let dest_frame = CaptureFrame::new(
        "seed content for the destination room", CaptureChannel::Typed, DEST_ROOM,
        LatticeAnchor::udc("000"), "anomaly-duty", "test-embed-v1");
    coord.capture(&handle, dest_frame, NOW).expect("seed capture");
    let owed_before_move = coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed");
    let settled = coord
        .run_anomaly_sweep_batch(&handle, owed_before_move.len(), NOW)
        .expect("settle batch");
    assert_eq!(settled, owed_before_move.len(), "precondition: every room starts scored");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW).expect("debt"), 0);

    // Move the outlier drawer from ROOM into DEST_ROOM.
    coord
        .reanchor_at(&handle, &moved, Some(DEST_ROOM), Some(WING), None, NOW)
        .expect("reanchor");

    let owed_after_move = coord.anomaly_sweep_owed_containers(&handle, NOW + 1).expect("owed").expect("listed");
    assert!(
        owed_after_move.iter().any(|c| c.wing == WING && c.room == ROOM),
        "the source room must be owed a rescoring — {owed_after_move:?}"
    );
    assert!(
        owed_after_move.iter().any(|c| c.wing == WING && c.room == DEST_ROOM),
        "the destination room must be owed a rescoring — {owed_after_move:?}"
    );
}
