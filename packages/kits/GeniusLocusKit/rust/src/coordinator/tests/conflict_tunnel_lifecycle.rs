// codechi:test rit
//! Conflict tunnel lifecycle and rejection history.
use super::*;
use super::support::*;

// Tunnel lifecycle: F21 (one proposed tunnel from two
// conflicting controlled transcripts, live-pair suppression on the
// second pass), F14 (withdrawn typed rejection at the same
// rule@version stays rejected), F15 (older-version rejection files
// a new instance), lexical-rejection independence, and F22
// (explicit replacement → supersedes tunnel → HistoricalSuccession,
// proposals stop; unknown replaced ids report unresolved).
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn conflict_tunnel_lifecycle_f21_f14_f15_f22() {
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};

    // --- F21 + live suppression ---
    let (coord, h) = open_one();
    let a = coord.capture(&h, cap_frame("Monday meeting."), NOW).unwrap();
    let b = coord.capture(&h, cap_frame("Thursday meeting."), NOW).unwrap();
    coord
        .capture_meeting_decisions(
            &h, "Decision: project-phoenix.launch_date = 2026-09-15", &a.id, NOW)
        .unwrap();
    coord
        .capture_meeting_decisions(
            &h, "Decision: project-phoenix.launch_date = 2026-10-01", &b.id, NOW)
        .unwrap();
    let first = coord.propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW).expect("propose");
    assert_eq!(first.sweep.counts.proven_contradiction, 1);
    assert_eq!(first.proposed_tunnel_ids.len(), 1, "F21: one proposed tunnel");
    assert_eq!(first.suppressed, 0);
    let estate = coord.estate_for(&h).unwrap();
    let tunnels: Vec<_> = estate
        .all_tunnels()
        .unwrap()
        .into_iter()
        .filter(|t| t.kind == TunnelKind::Contradicts)
        .collect();
    assert_eq!(tunnels.len(), 1);
    assert_eq!(tunnels[0].lifecycle(), TunnelLifecycle::Proposed);
    assert!(tunnels[0].label.starts_with("dcp: dim.decision.launch_date@1"));
    let second = coord.propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW).expect("propose again");
    assert!(second.proposed_tunnel_ids.is_empty());
    assert_eq!(second.suppressed, 1);

    // --- F14: same-version withdrawn rejection suppresses ---
    let (coord2, h2) = open_one();
    let a2 = coord2.capture(&h2, cap_frame("Meeting A."), NOW).unwrap();
    let b2 = coord2.capture(&h2, cap_frame("Meeting B."), NOW).unwrap();
    coord2
        .capture_meeting_decisions(
            &h2, "Decision: project-phoenix.launch_date = 2026-09-15", &a2.id, NOW)
        .unwrap();
    coord2
        .capture_meeting_decisions(
            &h2, "Decision: project-phoenix.launch_date = 2026-10-01", &b2.id, NOW)
        .unwrap();
    let plant = |label: &str, lifecycle: TunnelLifecycle| {
        let estate2 = coord2.estate_for(&h2).unwrap();
        let mut frame =
            tunnel_frame("study", "study", label);
        frame.source_drawer_id = Some(a2.id.clone());
        frame.target_drawer_id = Some(b2.id.clone());
        frame.kind = TunnelKind::Contradicts;
        frame.origin_class = TunnelOriginClass::Derived;
        frame.lifecycle = lifecycle;
        estate2.capture_tunnel(frame, NOW).unwrap();
    };
    plant("dcp: dim.decision.launch_date@1 result=old", TunnelLifecycle::Withdrawn);
    let f14 = coord2.propose_conflict_tunnels(&h2, "minilm-v6", 50, 10, NOW).expect("propose");
    assert!(f14.proposed_tunnel_ids.is_empty(), "F14: exact repeat stays rejected");
    assert_eq!(f14.suppressed, 1);

    // --- F15: older-version rejection renews / lexical independence ---
    let (coord3, h3) = open_one();
    let a3 = coord3.capture(&h3, cap_frame("Meeting A."), NOW).unwrap();
    let b3 = coord3.capture(&h3, cap_frame("Meeting B."), NOW).unwrap();
    coord3
        .capture_meeting_decisions(
            &h3, "Decision: project-phoenix.launch_date = 2026-09-15", &a3.id, NOW)
        .unwrap();
    coord3
        .capture_meeting_decisions(
            &h3, "Decision: project-phoenix.launch_date = 2026-10-01", &b3.id, NOW)
        .unwrap();
    {
        let estate3 = coord3.estate_for(&h3).unwrap();
        let mut frame =
            tunnel_frame("study", "study", "dcp: dim.decision.launch_date@0 result=ancient");
        frame.source_drawer_id = Some(a3.id.clone());
        frame.target_drawer_id = Some(b3.id.clone());
        frame.kind = TunnelKind::Contradicts;
        frame.origin_class = TunnelOriginClass::Derived;
        frame.lifecycle = TunnelLifecycle::Withdrawn;
        estate3.capture_tunnel(frame, NOW).unwrap();
        let mut lexical =
            tunnel_frame("study", "study", "hunter: numeric_divergence score=0.9");
        lexical.source_drawer_id = Some(a3.id.clone());
        lexical.target_drawer_id = Some(b3.id.clone());
        lexical.kind = TunnelKind::Contradicts;
        lexical.origin_class = TunnelOriginClass::Derived;
        lexical.lifecycle = TunnelLifecycle::Withdrawn;
        estate3.capture_tunnel(lexical, NOW).unwrap();
    }
    let f15 = coord3.propose_conflict_tunnels(&h3, "minilm-v6", 50, 10, NOW).expect("propose");
    assert_eq!(
        f15.proposed_tunnel_ids.len(),
        1,
        "F15: version bump + rejected lexical guess must not suppress a typed proof"
    );

    // --- F22: explicit replacement → historical, proposals stop ---
    let (coord4, h4) = open_one();
    let a4 = coord4.capture(&h4, cap_frame("Monday meeting."), NOW).unwrap();
    let b4 = coord4.capture(&h4, cap_frame("Thursday meeting."), NOW).unwrap();
    let first4 = coord4
        .capture_meeting_decisions(
            &h4, "Decision: project-phoenix.launch_date = 2026-09-15", &a4.id, NOW)
        .unwrap();
    let original_fact_id = first4.filed_fact_ids[0].clone();
    let second4 = coord4
        .capture_meeting_decisions(
            &h4,
            &format!(
                "Replaces decision {original_fact_id}: project-phoenix.launch_date = 2026-10-01"
            ),
            &b4.id,
            NOW,
        )
        .unwrap();
    let (filed, unresolved) =
        coord4.file_supersessions(&h4, &second4, NOW).expect("supersessions");
    assert_eq!(filed.len(), 1, "F22: one supersedes tunnel filed");
    assert!(unresolved.is_empty());
    let sweep = coord4.conflict_projection_sweep(&h4).expect("sweep");
    assert_eq!(sweep.counts.proven_contradiction, 0);
    assert_eq!(sweep.counts.historical_succession, 1);
    let proposals = coord4.propose_conflict_tunnels(&h4, "minilm-v6", 50, 10, NOW).expect("propose");
    assert!(proposals.proposed_tunnel_ids.is_empty());
    // Unknown replaced-fact id reports unresolved, files nothing.
    let ghost = coord4
        .capture_meeting_decisions(
            &h4,
            "Replaces decision no-such-fact: project-altair.launch_date = 2026-12-01",
            &b4.id,
            NOW,
        )
        .unwrap();
    let (ghost_filed, ghost_unresolved) =
        coord4.file_supersessions(&h4, &ghost, NOW).expect("ghost");
    assert!(ghost_filed.is_empty());
    assert_eq!(ghost_unresolved, vec!["no-such-fact".to_string()]);
}

// R-126 — a stored tunnel_lifecycle raw outside the declared four (4-7)
// reads as WITHDRAWN through the reader, so the tunnel settles as a
// DECLINE: it is part of rejection history and can suppress a renewal, and
// is never replayed as a live (Existing) pair. Raw 3 (declared withdrawn)
// is the control that must behave exactly like 4-7; raw 1 (proposed) is the
// live control. The older-version label (@0) is the not-live discriminator:
// a decline at an older rule version never suppresses, so the pair
// proposes; a live pair suppresses it. The current-version label (@1) shows
// the decline can suppress a renewal. Typed decode runs after the proposal
// pass and checks that neither decode nor the pass rewrote the stored
// bitmap or its lifecycle raw. The Swift port runs the same fixture and
// expectations (rejectionHistoryReadsUndeclaredLifecycleAsWithdrawn).
#[test]
fn conflict_tunnel_rejection_history_reads_undeclared_lifecycle_as_withdrawn() {
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
    use std::collections::BTreeMap;

    let mut failures = Vec::new();
    for raw in [1_i64, 3, 4, 5, 6, 7] {
        for label in [
            "dcp: dim.decision.launch_date@0 result=ancient",
            "dcp: dim.decision.launch_date@1 result=old",
        ] {
            let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
            let store = Arc::new(
                InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap()
            );
            let mut coord = EstateCoordinator::new();
            let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
            let a = coord.capture(&h, cap_frame("Meeting A."), NOW).unwrap();
            let b = coord.capture(&h, cap_frame("Meeting B."), NOW).unwrap();
            coord.capture_meeting_decisions(
                &h, "Decision: project-phoenix.launch_date = 2026-09-15", &a.id, NOW,
            ).unwrap();
            coord.capture_meeting_decisions(
                &h, "Decision: project-phoenix.launch_date = 2026-10-01", &b.id, NOW,
            ).unwrap();
            let estate = coord.estate_for(&h).unwrap();
            let mut frame = tunnel_frame("study", "study", label);
            frame.source_drawer_id = Some(a.id.clone());
            frame.target_drawer_id = Some(b.id.clone());
            frame.kind = TunnelKind::Contradicts;
            frame.origin_class = TunnelOriginClass::Derived;
            frame.lifecycle = TunnelLifecycle::Withdrawn;
            let planted = estate.capture_tunnel(frame, NOW).unwrap();
            // Replace only lifecycle bits 3–5 so the production row decoder
            // sees the reserved raw without changing other attributes.
            let operational = (planted.operational_bitmap & !(0b111_i64 << 3)) | (raw << 3);
            let updated = storage.row_store().update(
                "tunnels",
                BTreeMap::from([("operationalBitmap".into(), TypedValue::Bitmap(operational))]),
                &StoragePredicate::Eq(
                    Column::new("tunnels", "id"), TypedValue::Text(planted.id.clone()),
                ),
            ).unwrap();
            assert_eq!(updated, 1);

            let report = coord.propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW).unwrap();
            let renews = raw != 1 && label == "dcp: dim.decision.launch_date@0 result=ancient";
            let tunnels = estate.all_tunnels().unwrap();
            let decoded = tunnels.iter().find(|t| t.id == planted.id).unwrap();
            let expected_lifecycle = if raw == 1 {
                TunnelLifecycle::Proposed
            } else {
                TunnelLifecycle::Withdrawn
            };
            // Keep checking all cases after a mismatch so mutation output
            // covers every reserved raw and both declared controls.
            let actual = (
                report.sweep.counts.proven_contradiction,
                report.proposed_tunnel_ids.len(), report.suppressed,
                decoded.lifecycle(), decoded.operational_bitmap,
                (decoded.operational_bitmap >> 3) & 0b111,
            );
            let expected = (
                1, if renews { 1 } else { 0 }, if renews { 0 } else { 1 },
                expected_lifecycle, operational, raw,
            );
            if actual != expected {
                failures.push(format!("raw={raw}, label={label}: actual={actual:?}, expected={expected:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
