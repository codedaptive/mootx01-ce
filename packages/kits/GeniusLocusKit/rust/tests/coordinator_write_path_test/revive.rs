// codechi:test rit
// The revive verb round-trip through the GLK dispatch surface.

use genius_locus_kit::{VerbDispatchError, VerbError};

use super::support::{open_one, NOW};

// MARK: - revive round-trip through the GLK dispatch surface

/// capture → withdraw → mutate(Revive): the revive verb reaches LocusKit
/// through the GLK coordinator (the layer ARIA dispatches into) and a
/// withdrawn drawer returns to active. Re-reviving the now-active row
/// fails with the "already live" domain rule, proving the first revive
/// flipped the state to active. Mirrors the Swift VerbSurface round-trip.
#[test]
fn mutate_revive_from_withdrawn_round_trip() {
    use locus_kit::frames::MutationKind;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let (coord, handle) = open_one();
    let frame = CaptureFrame::new(
        "revive target",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    let drawer = coord.capture(&handle, frame, NOW).expect("capture");

    coord
        .withdraw(&handle, &drawer.id, Some("verb tests"), NOW)
        .expect("withdraw");

    // revive: withdrawn → active through the GLK verb surface.
    coord
        .mutate_at(&handle, &drawer.id, MutationKind::Revive, None, NOW)
        .expect("revive should succeed from withdrawn");

    // The row is now active; a second revive must refuse with the
    // already-live domain rule (proves the state actually flipped).
    let err = coord
        .mutate_at(&handle, &drawer.id, MutationKind::Revive, None, NOW)
        .unwrap_err();
    assert_eq!(
        err,
        VerbDispatchError::Verb(VerbError::DisciplineViolation {
            verb: "mutate".to_string(),
            from: 0,
            to: 0,
            reason: "revive: row is already live (Active); revive applies only to historical Cluster-B states".to_string(),
        }),
        "re-revive of an active row must fail by domain rule"
    );
}
