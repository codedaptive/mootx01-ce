// codechi:test rit
//! Maintenance accessors, the audit log, apriori caps and the matrix tier.
use super::*;
use super::support::*;

// ── Maintenance accessors and matrix tier ──

// ACC-1: all_drawers_bounded caps the read at `limit` rows from the
// storage tier; None reads the whole corpus (== all_drawers).
#[test]
fn acc1_all_drawers_bounded_caps_the_read() {
    let (coord, h) = open_one();
    for i in 0..5 {
        coord.capture(&h, cap_frame(&format!("c{i}")), NOW + i).expect("capture");
    }
    let two = coord.all_drawers_bounded(&h, Some(2)).expect("bounded");
    assert_eq!(two.len(), 2, "limit caps the read at 2 rows");
    let all = coord.all_drawers_bounded(&h, None).expect("unbounded");
    assert_eq!(all.len(), 5, "None reads the full corpus");
    assert_eq!(all.len(), coord.all_drawers(&h).expect("all").len());
}

// ACC-2: all_drawers_bounded on a stale handle raises EstateNotOpen.
#[test]
fn acc2_all_drawers_bounded_stale_handle_errors() {
    let (mut coord, h) = open_one();
    coord.close(&h).expect("close");
    let err = coord.all_drawers_bounded(&h, Some(1)).unwrap_err();
    assert!(matches!(err, VerbDispatchError::EstateNotOpen { .. }));
}

// ACC-3: room_level_fingerprints is wired through the GLK surface and
// returns the live container aggregate for an open estate. The capture
// path ORs each drawer's bitmaps into the container_fingerprints
// aggregate, so a captured drawer makes the room-level read non-empty.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn acc3_room_level_fingerprints_returns_live_aggregate() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("alpha"), NOW).expect("capture");
    let entries = coord.room_level_fingerprints(&h).expect("room-level FP read");
    // cap_frame files into room "study"; the capture-time OR-in creates its
    // room-level row. The wing-rollup row (room == "") is excluded by
    // room_level_entries, so one entry proves the OR-in fired.
    assert_eq!(entries.len(), 1, "the captured drawer's room is enumerated");
    assert_eq!(entries[0].room, "study");
}

// ACC-4: current_audit_log feeds the unified log from the estate's audit
// trail; a captured drawer produces a non-empty, verifiable chain.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn acc4_current_audit_log_feeds_and_verifies() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("alpha"), NOW).expect("capture");
    let log = coord.current_audit_log(&h).expect("current audit log");
    assert!(!log.is_empty(), "a captured drawer yields audit entries");
    // The freshly-fed chain verifies clean.
    let report = coord.verify_audit_chain(&h).expect("verify");
    assert!(report.valid, "fed chain is intact");
    assert_eq!(report.entry_count, log.count());
    assert!(report.first_broken_at_millis.is_none());
}

// CAP-1: MAX_APRIORI_AUDIT_ENTRIES constant guard. If the cap is ever
// changed, this test fails loudly rather than silently regressing the
// safety property.
#[test]
fn cap1_max_apriori_audit_entries_constant_is_50000() {
    assert_eq!(
        EstateCoordinator::MAX_APRIORI_AUDIT_ENTRIES,
        50_000,
        "MAX_APRIORI_AUDIT_ENTRIES must be 50,000; change only with documented rationale"
    );
}

// CAP-2: zero-limit edge case — mine_apriori_rules_with_limit(limit=0)
// must not panic and must return an empty rule set (no entries, no rows,
// no associations). Verifies the slice is bounds-safe at limit=0.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn cap2_zero_entry_limit_returns_empty_without_panic() {
    let (coord, h) = open_one();
    // Populate the estate so it has audit entries.
    for _ in 0..4 {
        coord.capture(&h, cap_frame("study"), NOW).expect("capture");
    }
    let thresholds = substrate_ml::apriori_mining::AprioriThresholds::new(
        0.0, 0.0, 0.0, 2,
    );
    // entry_limit=0 means the slice is empty; Apriori over zero rows
    // is vacuously empty. Must not panic.
    let out = coord
        .mine_apriori_rules_with_limit(&h, thresholds, 0)
        .expect("must not error on zero-limit");
    assert!(
        out.is_empty(),
        "zero-limit window must produce no rules (no transactions)"
    );
}

// CAP-3: behavioral — when entry_limit is smaller than the full audit log,
// only the most-recent entries (HLC-ascending tail) are mined. Injects
// entries via real captures, then uses mine_apriori_rules_with_limit to
// restrict to a subset and verifies it returns without error. We cannot
// control the exact values produced by capture, but we can prove:
//   (a) full-limit ≥ entries (no truncation): result same as mine_apriori_rules.
//   (b) limit=1 (one entry, one row-attribute row): cannot form associations.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn cap3_entry_limit_restricts_mining_window() {
    let (coord, h) = open_one();
    // Capture 4 rows to populate the audit trail.
    for _ in 0..4 {
        coord.capture(&h, cap_frame("study"), NOW).expect("capture");
    }
    let thresholds = substrate_ml::apriori_mining::AprioriThresholds::new(
        0.0, 0.0, 0.0, 2,
    );

    // Full-size limit (larger than any realistic audit log for this test):
    // must agree with mine_apriori_rules.
    let full_out = coord
        .mine_apriori_rules_with_limit(&h, thresholds, 100_000)
        .expect("full limit must not error");
    let canonical_out = coord
        .mine_apriori_rules(&h, thresholds)
        .expect("canonical path must not error");
    assert_eq!(
        full_out, canonical_out,
        "full-limit path and canonical path must return identical results"
    );

    // Limit=1: a single audit entry produces at most one RowAttributeView
    // row with one item; Apriori needs ≥2 items per transaction for rules.
    // Result must not panic and must be empty or rule-free.
    let single_out = coord
        .mine_apriori_rules_with_limit(&h, thresholds, 1)
        .expect("single-entry limit must not error");
    // A single-entry row can produce at most one item, which cannot form
    // an antecedent+consequent pair — no rules are possible.
    assert!(
        single_out.is_empty(),
        "single-entry window cannot produce Apriori rules"
    );
}

// ACC-5: current_audit_log is idempotent — re-reading the same trail
// produces an unchanged entry count.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn acc5_current_audit_log_is_idempotent() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("alpha"), NOW).expect("capture");
    let first = coord.current_audit_log(&h).expect("current audit log 1").count();
    let second = coord.current_audit_log(&h).expect("current audit log 2").count();
    assert_eq!(first, second, "re-reading the same trail yields the same entry count");
}

// ACC-6: verify_audit_chain on an empty (freshly opened) estate is
// vacuously valid with zero entries.
#[test]
fn acc6_verify_audit_chain_empty_estate_is_valid() {
    let (coord, h) = open_one();
    let report = coord.verify_audit_chain(&h).expect("verify");
    assert!(report.valid);
    assert_eq!(report.entry_count, 0);
    assert!(report.first_broken_at_millis.is_none());
}

// ACC-7: register_matrix_tier installs a tier the accessor reads back;
// an unregistered estate reads None.
#[test]
fn acc7_register_matrix_tier_round_trips() {
    let (mut coord, h) = open_one();
    assert!(coord.matrix_tier(&h).is_none(), "fresh estate has no tier");
    let tier = crate::matrix::MatrixTier::default();
    coord.register_matrix_tier(&h, tier);
    assert!(coord.matrix_tier(&h).is_some(), "tier registered and readable");
}

// ACC-8: rebuild_derived_accelerators feeds the audit log and installs a
// matrix tier — the moot_dream matrix-rebuild step's substrate path.
#[test]
fn acc8_rebuild_derived_accelerators_installs_tier() {
    let (mut coord, h) = open_one();
    coord.capture(&h, cap_frame("alpha"), NOW).expect("capture");
    assert!(coord.matrix_tier(&h).is_none(), "no tier before rebuild");
    coord.rebuild_derived_accelerators(&h, NOW).expect("rebuild");
    assert!(coord.matrix_tier(&h).is_some(), "tier present after rebuild");
    // The audit log was fed as part of the rebuild.
    assert!(!coord.current_audit_log(&h).expect("log").is_empty());
}

// REBUILD-DRAINING: a draining estate refuses the rebuild with EstateQuiesced
// before any work runs, and installs no tier. The public `drain` passes
// through Draining to Quiesced in one call, so the Draining state is set
// directly on the mount-state map.
#[test]
fn rebuild_draining_is_quiesced() {
    let (mut coord, h) = open_one();
    coord.mount_states.insert(h, EstateMountState::Draining);
    let err = coord.rebuild_derived_accelerators(&h, NOW).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateQuiesced { .. }),
        "draining rebuild: got {err:?}"
    );
    assert!(coord.matrix_tier(&h).is_none(), "refused rebuild installs no tier");
}

// ACC-9: closing an estate drops its audit log and matrix tier — a stale
// handle no longer resolves to a live log or tier.
#[test]
fn acc9_close_drops_audit_log_and_matrix_tier() {
    let (mut coord, h) = open_one();
    coord.register_matrix_tier(&h, crate::matrix::MatrixTier::default());
    coord.close(&h).expect("close");
    assert!(coord.matrix_tier(&h).is_none(), "tier dropped on close");
    let err = coord.audit_log(&h).unwrap_err();
    assert!(matches!(err, VerbDispatchError::EstateNotOpen { .. }));
}
