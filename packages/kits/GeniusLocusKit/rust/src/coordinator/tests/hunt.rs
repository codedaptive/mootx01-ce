// codechi:test rit
//! The contradiction hunt: proposals, guards, dedup, borderline, ceiling and watermark.
use super::*;
use super::support::*;

// ── Contradiction hunt ──

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_strong_cue_proposes_tunnel() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    let a = hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    let b = hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);

    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt");
    assert!(report.vector_store_available);
    assert_eq!(report.proposed.len(), 1);
    let proposal = &report.proposed[0];
    assert_eq!(proposal.cue_kind, "value_divergence");
    let ids: std::collections::HashSet<&str> =
        [proposal.source_drawer_id.as_str(), proposal.target_drawer_id.as_str()]
            .into_iter()
            .collect();
    assert_eq!(ids, [a.id.as_str(), b.id.as_str()].into_iter().collect());

    // The tunnel persisted with the hunter's review state.
    let estate = coord.estate_for_verb(&h).unwrap();
    let tunnels = estate.all_tunnels().unwrap();
    let tunnel = tunnels.iter().find(|t| t.id == proposal.tunnel_id).unwrap();
    assert_eq!(tunnel.kind, locus_kit::tunnel_operational::TunnelKind::Contradicts);
    assert_eq!(
        tunnel.lifecycle(),
        locus_kit::tunnel_operational::TunnelLifecycle::Proposed
    );
    assert_eq!(
        tunnel.origin_class(),
        locus_kit::tunnel_operational::TunnelOriginClass::Derived
    );
    assert_eq!(tunnel.added_by, "contradiction-hunter");
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_strong_cue_refuses_quiesced_before_filing() {
    let (mut coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);
    coord.quiesce(&h).expect("quiesce");

    let error = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect_err("quiesced strong-candidate filing must refuse");
    assert!(matches!(error, VerbDispatchError::EstateQuiesced { .. }));
    let estate = coord.estate_for(&h).expect("estate remains readable");
    assert!(estate.all_tunnels().expect("tunnels").is_empty());
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_dedup_is_durable_across_rejection() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);

    let first = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt 1");
    assert_eq!(first.proposed.len(), 1);

    let second = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt 2");
    assert!(second.proposed.is_empty());
    assert_eq!(second.deduplicated, 1);

    // Reject the proposal — the withdrawn tunnel still settles the pair.
    let estate = coord.estate_for_verb(&h).unwrap();
    estate
        .respond_to_tunnel(&first.proposed[0].tunnel_id, false, "tests", None, NOW + 1)
        .expect("reject");
    let third = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt 3");
    assert!(third.proposed.is_empty());
    assert_eq!(third.deduplicated, 1);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_borderline_is_returned_not_persisted() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "Bob lives in Paris", &near);
    hunt_plant(&coord, &h, &vs, "Bob does not live in Paris", &near);

    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt");
    assert!(report.proposed.is_empty());
    assert_eq!(report.borderline.len(), 1);
    assert_eq!(report.borderline[0].cue_kind, "negation_asymmetry");
    assert!(!report.borderline[0].source_snippet.is_empty());

    let estate = coord.estate_for_verb(&h).unwrap();
    let contradicts = estate
        .all_tunnels()
        .unwrap()
        .into_iter()
        .filter(|t| t.kind == locus_kit::tunnel_operational::TunnelKind::Contradicts)
        .count();
    assert_eq!(contradicts, 0);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_protected_candidates_are_excluded_by_default_ceiling() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    let normal = coord
        .capture(&h, cap_frame("Bob lives in Paris"), NOW)
        .expect("capture normal");
    let mut secret_frame = cap_frame("Bob does not live in Paris SECRET-DO-NOT-ECHO");
    secret_frame.sensitivity = locus_kit::adjectives::AdjectiveSensitivity::Secret;
    let secret = coord
        .capture(&h, secret_frame, NOW)
        .expect("capture secret");
    for drawer in [&normal, &secret] {
        vs.add_vector(&drawer.id, &near, "minilm-v6", "1.0", NOW)
            .expect("add vector");
    }

    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt");
    assert!(report.proposed.is_empty());
    assert!(report.borderline.is_empty());
    assert_eq!(report.pairs_screened, 0);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_guards_and_missing_vector_store() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the deploy pipeline is green", &near);
    hunt_plant(&coord, &h, &vs, "quarterly budget review notes", &near);

    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt");
    assert!(report.proposed.is_empty());
    assert!(report.borderline.is_empty());
    assert_eq!(report.pairs_screened, 1);

    // A coordinator with no registered VectorStore reports the gap honestly.
    let (bare, bare_h) = open_one();
    let bare_report = bare
        .hunt_contradictions(&bare_h, "minilm-v6", 50, None, 64, NOW)
        .expect("bare hunt");
    assert!(!bare_report.vector_store_available);
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunt_watermark_skips_old_pairs() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);

    // Watermark after both captures: nothing is new enough.
    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, Some(i64::MAX), 64, NOW)
        .expect("hunt");
    assert!(report.proposed.is_empty());
    assert_eq!(report.pairs_screened, 0);
}
