// codechi:test rit
//! The conflict sweep: proof, supersession, meeting decisions and the sensitivity ceiling.
use super::*;
use super::support::*;

// Estate seam for the conflict sweep:
// two captured drawers, two active facts on one coordinate with
// exclusive values → proven: 1; then an ACTIVE supersedes tunnel
// between the source drawers converts the pair to
// HistoricalSuccession (F06 end-to-end).
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn conflict_sweep_proves_then_supersedes() {
    use locus_kit::kg_fact::KGFact;
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

    let (coord, h) = open_one();
    let estate = coord.estate_for(&h).expect("estate");
    let a = coord.capture(&h, cap_frame("Employer claim one."), NOW).unwrap();
    let b = coord.capture(&h, cap_frame("Employer claim two."), NOW).unwrap();
    estate
        .add_kg_fact(&KGFact::new(
            "fact-a".into(),
            "Sarah Chen C0".into(),
            "Employer".into(),
            "Acme Robotics".into(),
            a.id.clone(),
            NOW,
        ))
        .unwrap();
    estate
        .add_kg_fact(&KGFact::new(
            "fact-b".into(),
            "Sarah Chen C0".into(),
            "Employer".into(),
            "Beta Corp".into(),
            b.id.clone(),
            NOW,
        ))
        .unwrap();

    let first = coord.conflict_projection_sweep(&h).expect("sweep");
    assert_eq!(first.diagnostics.scanned, 2);
    assert_eq!(first.diagnostics.projected, 2);
    assert_eq!(first.pairs_evaluated, 1);
    assert_eq!(first.counts.proven_contradiction, 1);

    let mut frame = tunnel_frame("study", "study", "supersession accepted in review");
    frame.source_drawer_id = Some(a.id.clone());
    frame.target_drawer_id = Some(b.id.clone());
    frame.kind = TunnelKind::Supersedes;
    frame.lifecycle = TunnelLifecycle::Active;
    estate.capture_tunnel(frame, NOW).unwrap();

    let second = coord.conflict_projection_sweep(&h).expect("sweep");
    assert_eq!(second.counts.proven_contradiction, 0);
    assert_eq!(second.counts.historical_succession, 1);
}

// Meeting decision filing seam:
// golden deterministic fact id, active filing + replay skip, the
// replaces-reference carry, and the F21 case (two conflicting
// controlled transcripts prove through the typed sweep).
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn meeting_decisions_file_and_prove() {
    let (coord, h) = open_one();

    // Golden deterministic fact id: any change to the derivation breaks this pin.
    assert_eq!(
        EstateCoordinator::meeting_decision_fact_id(
            "drawer-t1",
            "project-phoenix",
            "decision:launch_date",
            "2026-09-15"
        ),
        "a4adaa374550adaeb5fdd72c6648f983567217fc1f6ad2b1b39dc30a8b6d89ac"
    );

    let a = coord.capture(&h, cap_frame("Monday planning meeting."), NOW).unwrap();
    let b = coord.capture(&h, cap_frame("Thursday follow-up meeting."), NOW).unwrap();

    let transcript_a = "Attendees: the platform group.\n\
                        Decision: project-phoenix.launch_date = 2026-09-15\n\
                        Decision: they.launch_date = 2026-10-01";
    let first = coord
        .capture_meeting_decisions(&h, transcript_a, &a.id, NOW)
        .expect("capture decisions");
    assert_eq!(first.filed_fact_ids.len(), 1);
    assert!(first.skipped_existing_ids.is_empty());
    assert_eq!(first.extraction.rejected.len(), 1);

    // Replay skips instead of erroring or duplicating.
    let replay = coord
        .capture_meeting_decisions(&h, transcript_a, &a.id, NOW)
        .expect("replay");
    assert!(replay.filed_fact_ids.is_empty());
    assert_eq!(replay.skipped_existing_ids, first.filed_fact_ids);

    // Replaces reference carried, keyed by the filed fact id.
    let rep = coord
        .capture_meeting_decisions(
            &h,
            "Replaces decision abc-123: project-altair.launch_date = 2026-11-01",
            &a.id,
            NOW,
        )
        .expect("replaces");
    let rep_id = rep.filed_fact_ids[0].clone();
    assert_eq!(rep.replaces_by_fact_id.get(&rep_id).map(String::as_str), Some("abc-123"));

    // F21: the conflicting second transcript proves
    // through the typed sweep.
    coord
        .capture_meeting_decisions(
            &h,
            "Decision: project-phoenix.launch_date = 2026-10-01",
            &b.id,
            NOW,
        )
        .expect("conflicting transcript");
    let report = coord.conflict_projection_sweep(&h).expect("sweep");
    assert_eq!(report.counts.proven_contradiction, 1);
    assert_eq!(report.proven[0].outcome.key, "decision:project-phoenix");
}

// The Elevated sensitivity ceiling on typed proposals: restricted, secret and
// mixed pairs are PROVEN by the sweep but never proposed and never
// persisted; a normal+elevated pair still proposes, so the gate does
// not over-filter the tier it is supposed to admit.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn conflict_proposal_respects_sensitivity_ceiling() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::kg_fact::KGFact;
    use locus_kit::tunnel_operational::TunnelKind;

    // Plant two conflicting employer claims whose source drawers carry
    // the given sensitivities, run one proposal pass, and report both
    // the pass result and how many contradicts tunnels actually reached
    // the estate. Same event time on both drawers → validity overlap →
    // the pair genuinely proves, which is what makes the gate the only
    // thing that can stop the write.
    let propose_for_pair = |sa: AdjectiveSensitivity, sb: AdjectiveSensitivity| {
        let (coord, h) = open_one();
        let estate = coord.estate_for(&h).expect("estate");
        let mut frame_a = cap_frame("Employer claim one.");
        frame_a.sensitivity = sa;
        let mut frame_b = cap_frame("Employer claim two.");
        frame_b.sensitivity = sb;
        let a = coord.capture(&h, frame_a, NOW).unwrap();
        let b = coord.capture(&h, frame_b, NOW).unwrap();
        estate
            .add_kg_fact(&KGFact::new(
                "fact-a".into(),
                "Sarah Chen C0".into(),
                "Employer".into(),
                "Acme Robotics".into(),
                a.id.clone(),
                NOW,
            ))
            .unwrap();
        estate
            .add_kg_fact(&KGFact::new(
                "fact-b".into(),
                "Sarah Chen C0".into(),
                "Employer".into(),
                "Beta Corp".into(),
                b.id.clone(),
                NOW,
            ))
            .unwrap();
        let report = coord.propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW).expect("propose");
        let persisted = estate
            .all_tunnels()
            .unwrap()
            .into_iter()
            .filter(|t| t.kind == TunnelKind::Contradicts)
            .count();
        (report, persisted)
    };

    // Restricted + restricted: proven, never proposed, and counted as a
    // ceiling skip rather than folded into the dedup tally.
    let (restricted, restricted_persisted) = propose_for_pair(
        AdjectiveSensitivity::Restricted,
        AdjectiveSensitivity::Restricted,
    );
    assert_eq!(restricted.sweep.counts.proven_contradiction, 1);
    assert!(restricted.proposed_tunnel_ids.is_empty());
    assert_eq!(restricted.ceiling_skipped, 1);
    assert_eq!(restricted.suppressed, 0);
    assert_eq!(
        restricted_persisted, 0,
        "no tunnel may be written for a finding above the ceiling"
    );

    // Secret is not a special case — it is the same raw comparison.
    let (secret, secret_persisted) =
        propose_for_pair(AdjectiveSensitivity::Secret, AdjectiveSensitivity::Secret);
    assert_eq!(secret.sweep.counts.proven_contradiction, 1);
    assert!(secret.proposed_tunnel_ids.is_empty());
    assert_eq!(secret.ceiling_skipped, 1);
    assert_eq!(secret.suppressed, 0);
    assert_eq!(secret_persisted, 0);

    // MAX rule: one normal endpoint does not rescue a restricted one.
    let (mixed, mixed_persisted) = propose_for_pair(
        AdjectiveSensitivity::Normal,
        AdjectiveSensitivity::Restricted,
    );
    assert_eq!(mixed.sweep.counts.proven_contradiction, 1);
    assert!(mixed.proposed_tunnel_ids.is_empty());
    assert_eq!(mixed.ceiling_skipped, 1);
    assert_eq!(mixed_persisted, 0);

    // Elevated is INSIDE the mineable Normal tier (normal + elevated),
    // so this pair must still propose exactly one tunnel.
    let (elevated, elevated_persisted) =
        propose_for_pair(AdjectiveSensitivity::Normal, AdjectiveSensitivity::Elevated);
    assert_eq!(elevated.sweep.counts.proven_contradiction, 1);
    assert_eq!(elevated.proposed_tunnel_ids.len(), 1);
    assert_eq!(elevated.ceiling_skipped, 0);
    assert_eq!(elevated.suppressed, 0);
    assert_eq!(elevated_persisted, 1);
}
