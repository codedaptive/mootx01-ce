// codechi:test rit
//! The tunnel review ladder: tiered filing, rejection suppression, endorse and the review OCC guard.
use super::*;
use super::support::*;

// ── Review ladder ──

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn tier3_filing_happy_path_and_live_suppression() {
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);

    let report = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose");
    assert!(report.proposed_tunnel_ids.is_empty(), "no typed proof planted");
    assert!(report.proposed_tier2_ids.is_empty());
    assert_eq!(report.proposed_tier3_ids.len(), 1);

    let estate = coord.estate_for_verb(&h).unwrap();
    let tunnels: Vec<_> = estate
        .all_tunnels()
        .unwrap()
        .into_iter()
        .filter(|t| t.kind == TunnelKind::Contradicts)
        .collect();
    assert_eq!(tunnels.len(), 1);
    let filed = &tunnels[0];
    assert_eq!(filed.lifecycle(), TunnelLifecycle::Proposed);
    assert!(filed.label.starts_with("tier3:value_divergence@1 "));
    assert!(!filed.is_endorsed() && !filed.is_contested());

    // Second pass: the live proposal suppresses re-filing.
    let second = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose again");
    assert!(second.proposed_tier3_ids.is_empty());
    assert!(second.suppressed >= 1);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn user_reject_t1_suppresses_lower_tier_refiling() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    let a = hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    let b = hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);
    coord
        .add_kg_fact(&h, "Sarah Chen L1", "Employer", "Acme Robotics", &a.id, NOW)
        .unwrap();
    coord
        .add_kg_fact(&h, "Sarah Chen L1", "Employer", "Beta Corp", &b.id, NOW)
        .unwrap();

    // Tier-1 files first; its live claim suppresses the tier-3
    // filing of the same pair within the same pass.
    let first = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose");
    assert_eq!(first.proposed_tunnel_ids.len(), 1);
    assert!(first.proposed_tier3_ids.is_empty());

    // The user rejects the PROOF.
    let estate = coord.estate_for_verb(&h).unwrap();
    estate
        .respond_to_tunnel(&first.proposed_tunnel_ids[0], false, "bob", None, NOW)
        .unwrap();

    // Re-propose: tier-1 stays rejected (F14) AND the tier-3 maybe
    // is suppressed too — the user did not want this pair.
    let second = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose again");
    assert!(second.proposed_tunnel_ids.is_empty());
    assert!(second.proposed_tier2_ids.is_empty());
    assert!(second.proposed_tier3_ids.is_empty());
    assert!(second.suppressed >= 2);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn ai_reject_t3_never_suppresses_typed_t1() {
    use crate::brain::tiered_contradiction_search::ContradictionTier;
    use locus_kit::tunnel_operational::TunnelLifecycle;
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    let a = hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    let b = hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);

    // Tier-3 files, then a model reviewer rejects it (withdraw).
    let first = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose");
    let tier3_id = first.proposed_tier3_ids[0].clone();
    let (withdrawn, contested) = coord
        .object_to_tunnel(&h, &tier3_id, "claude", ContradictionTier::LexicalValue, NOW)
        .expect("object");
    assert!(withdrawn);
    assert!(!contested);
    // The withdrawal carries the model's identity — reopenable.
    let estate = coord.estate_for_verb(&h).unwrap();
    let loaded = estate.get_tunnel(&tier3_id).unwrap().unwrap();
    assert_eq!(loaded.lifecycle(), TunnelLifecycle::Withdrawn);
    let ledger = locus_kit::tunnel_review_ledger::TunnelReviewLedger::parse(
        loaded.ext.as_deref(),
    )
    .unwrap();
    assert_eq!(ledger.objections.len(), 1);
    assert_eq!(ledger.objections[0].by, "claude");
    assert_eq!(ledger.reviewed_by.as_deref(), Some("claude"));

    // Typed proof arrives: tier 1 proposes DESPITE the tier-3
    // rejection (lower never suppresses higher); tier-3 stays
    // suppressed (same renewal key).
    coord
        .add_kg_fact(&h, "Sarah Chen L2", "Employer", "Acme Robotics", &a.id, NOW)
        .unwrap();
    coord
        .add_kg_fact(&h, "Sarah Chen L2", "Employer", "Beta Corp", &b.id, NOW)
        .unwrap();
    let second = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose again");
    assert_eq!(second.proposed_tunnel_ids.len(), 1);
    assert!(second.proposed_tier3_ids.is_empty());
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn endorse_is_idempotent_contested_detected_user_accept_unchanged() {
    use crate::brain::tiered_contradiction_search::ContradictionTier;
    use locus_kit::tunnel_operational::TunnelLifecycle;
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);
    let report = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, NOW)
        .expect("propose");
    let id = report.proposed_tier3_ids[0].clone();

    // Endorse: bit 14 set, stays proposed, one vote per endorser.
    let (new1, count1, contested1) = coord
        .endorse_tunnel(&h, &id, "claude", ContradictionTier::LexicalValue, NOW)
        .expect("endorse");
    assert!(new1 && count1 == 1 && !contested1);
    let (new2, count2, _) = coord
        .endorse_tunnel(&h, &id, "claude", ContradictionTier::LexicalValue, NOW + 60_000)
        .expect("re-endorse");
    assert!(!new2, "idempotent per endorser");
    assert_eq!(count2, 1);

    let estate = coord.estate_for_verb(&h).unwrap();
    let endorsed = estate.get_tunnel(&id).unwrap().unwrap();
    assert!(endorsed.is_endorsed());
    assert_eq!(
        endorsed.lifecycle(),
        TunnelLifecycle::Proposed,
        "endorsed is NOT a lifecycle case"
    );

    // A second family objects → contested, STAYS proposed.
    let (withdrawn, contested) = coord
        .object_to_tunnel(
            &h, &id, "apple-onboard", ContradictionTier::LexicalValue, NOW + 120_000,
        )
        .expect("object");
    assert!(!withdrawn, "a contested proposal stays for the user");
    assert!(contested);
    let contested_tunnel = estate.get_tunnel(&id).unwrap().unwrap();
    assert!(contested_tunnel.is_contested() && contested_tunnel.is_endorsed());
    assert_eq!(contested_tunnel.lifecycle(), TunnelLifecycle::Proposed);

    // Contested floats to the top of its tier band in the queue.
    let ledger = locus_kit::tunnel_review_ledger::TunnelReviewLedger::parse(
        contested_tunnel.ext.as_deref(),
    )
    .unwrap();
    let entry = crate::brain::review_queue::entry_for(&contested_tunnel, &ledger);
    let quiet = crate::brain::review_queue::ReviewQueueEntry {
        tunnel_id: "quiet".to_string(),
        tier: 3,
        contested: false,
        weight: 5.0,
        recency_iso: "2026-08-07T12:00:00Z".to_string(),
    };
    let ranked = crate::brain::review_queue::rank(vec![quiet, entry]);
    assert_eq!(ranked[0].tunnel_id, id);

    // The user path, unchanged, is the ONLY activation.
    estate.respond_to_tunnel(&id, true, "bob", None, NOW).unwrap();
    let active = estate.get_tunnel(&id).unwrap().unwrap();
    assert_eq!(active.lifecycle(), TunnelLifecycle::Active);
    // And a settled tunnel cannot be endorsed.
    assert!(coord
        .endorse_tunnel(&h, &id, "claude", ContradictionTier::LexicalValue, NOW)
        .is_err());
}

// GK-01: Regression test for the OCC guard in DrawerStoreCore::stamp_tunnel_review.
//
// Scenario: a model computes an endorsed bitmap from a proposed tunnel, but the
// user accepts the tunnel before the model's write lands. stamp_tunnel_review must
// reject the stale write with TunnelNoLongerProposed so the user's acceptance is
// not clobbered. Tested at the DrawerStore primitive level — that is where the guard
// lives. The coordinator's endorse_tunnel / object_to_tunnel receive
// TunnelNoLongerProposed from stamp_tunnel_review and handle it as a no-op,
// exercised via their own return-value paths.
#[test]
fn stamp_tunnel_review_rejects_stale_write_after_user_accept() {
    use locus_kit::estate::Estate;
    use locus_kit::frames::TunnelCaptureFrame;
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
    use locus_kit::error::LocusKitError;

    // Stand up a bare LocusKit estate with a typed Arc so we can call
    // stamp_tunnel_review directly — no GLK coordinator needed here.
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let estate = Estate::create(
        store.clone(),
        OwnerCredentials::new("owner"),
        None,
    ).expect("estate");

    // File a Proposed tunnel.
    let mut frame = TunnelCaptureFrame::new(
        "wing_a", "room_1", "wing_b", "room_2", "contradicts", "bilby",
    );
    frame.kind = TunnelKind::Contradicts;
    frame.origin_class = TunnelOriginClass::Derived;
    frame.lifecycle = TunnelLifecycle::Proposed;
    let tunnel = estate.capture_tunnel(frame, NOW).expect("capture");

    // Compute the endorsed bitmap that the model would compute before the user acts.
    let endorsed_bitmap = tunnel.with_endorsed().operational_bitmap;

    // User accepts the tunnel — lifecycle moves Proposed → Active.
    estate
        .respond_to_tunnel(&tunnel.id, true, "bob", None, NOW + 1)
        .expect("accept");
    let accepted = store.get_tunnel(&tunnel.id).expect("get ok").expect("exists");
    assert_eq!(accepted.lifecycle(), TunnelLifecycle::Active, "must be active after accept");

    // Model tries to write its stale endorsed bitmap — must be rejected.
    let result = store.stamp_tunnel_review(&tunnel.id, endorsed_bitmap, None);
    assert!(
        matches!(result, Err(LocusKitError::TunnelNoLongerProposed { .. })),
        "stale write must be rejected with TunnelNoLongerProposed; got {:?}", result
    );

    // Tunnel must remain Active with no endorsed bit set.
    let after = store.get_tunnel(&tunnel.id).expect("get ok").expect("exists");
    assert_eq!(
        after.lifecycle(), TunnelLifecycle::Active,
        "user acceptance must not be overwritten by stale model vote"
    );
    assert!(
        !after.is_endorsed(),
        "stale endorsed bit must not be applied by rejected write"
    );
}
