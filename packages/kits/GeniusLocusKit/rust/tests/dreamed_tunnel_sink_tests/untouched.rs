// codechi:test rit
//! Twin of Swift `DreamedTunnelUntouchedTests`.

use genius_locus_kit::{DreamGateVerdict, DreamedTunnelCandidate, DreamedTunnelOutcome};
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;

use super::support::{NOW, audit_count, drawer, gated, open, pair};

// Gate 3: a declared tunnel for the pair, in either endpoint order, blocks
// creation and is left byte for byte as it was, with no audit event.
#[test]
fn declared_tunnel_is_untouched() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let mut frame = TunnelCaptureFrame::new("w", "dream-room", "w", "dream-room", "declared", "user");
    frame.source_drawer_id = Some(b.clone());
    frame.target_drawer_id = Some(a.clone());
    frame.kind = TunnelKind::References;
    let declared = coordinator.capture_tunnel(&handle, frame, NOW).expect("declared").id;
    let estate = coordinator.estate_for(&handle).expect("estate");
    let before = estate.get_tunnel(&declared).expect("read").expect("present");
    assert!(!before.is_dreamed());
    let audit_before = audit_count(&coordinator, &handle);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::DeclaredTunnelPresent { tunnel_id: declared.clone() }]);
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
    let estate = coordinator.estate_for(&handle).expect("estate");
    assert_eq!(estate.get_tunnel(&declared).expect("read").expect("present"), before);
    assert_eq!(
        pair(&coordinator, &handle, &a, &b).iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
        vec![declared]
    );
}

// Gate 4: a candidate that did not pass the § 12.5 gate writes nothing.
#[test]
fn ungated_candidate_writes_nothing() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let candidate = DreamedTunnelCandidate {
        source_drawer_id: a,
        target_drawer_id: b,
        gate: DreamGateVerdict::NotPassed,
        new_tunnel_id: Uuid::new_v4(),
    };
    let audit_before = audit_count(&coordinator, &handle);

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[candidate], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::GateNotPassed]);
    assert!(coordinator.estate_for(&handle).expect("estate").all_tunnels().expect("tunnels").is_empty());
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
}

// An active dreamed tunnel for the pair suppresses a second write, and a
// repeated pair inside one batch is written once.
#[test]
fn active_dreamed_tunnel_suppresses() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let id = Uuid::new_v4();

    let report = coordinator
        .write_dreamed_tunnels(
            &handle, &[gated(&a, &b, id), gated(&b, &a, Uuid::new_v4())], 10, "dreaming-daemon", NOW,
        )
        .expect("write");

    assert_eq!(report.outcomes, vec![
        DreamedTunnelOutcome::Created { tunnel_id: id.to_string().to_uppercase() },
        DreamedTunnelOutcome::DreamedTunnelPresent { tunnel_id: id.to_string().to_uppercase() },
    ]);
    assert_eq!(pair(&coordinator, &handle, &a, &b).len(), 1);
}

// A candidate whose endpoint names no live drawer writes nothing.
#[test]
fn missing_endpoint_writes_nothing() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, "no-such-drawer", Uuid::new_v4())], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::EndpointMissing { drawer_id: "no-such-drawer".to_string() }]);
    assert!(coordinator.estate_for(&handle).expect("estate").all_tunnels().expect("tunnels").is_empty());
}
