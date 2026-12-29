// codechi:test rit
// Past 150 lines: its five GRT-07 mode-4 time-aging tests are one behaviour, moved whole.

use genius_locus_kit::{CustodyMode, DecayPolicy, FederatedReadRefusalReason, GeniusLocusKitError, GrantLifetime, GrantOptions, GrantScope, IssueGrantResult, ReSharePermission};
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{NOW, NOW_F64, open_coord, open_two_estate_coord};

// ---------------------------------------------------------------------------
// GRT-07 — mode-4 time-aging custody (restored mode-4 slot)
//
// Mode 4 (`CustodyMode::TimeAging`) restores the Appendix B mode-4 slot as a
// deterministic software decay policy. The effective content level halves every
// half-life of elapsed time since started_at, floored at floor, computed against
// an injected `now`. These tests pin the SAME attenuation values the Swift
// `GRT04_TimeAgingCustodyTests` assert, so the discrete decay schedule is
// bit-comparable across ports.
// ---------------------------------------------------------------------------

/// GRT-07a: `DecayPolicy::effective_level` halves each half-life and floors.
///
/// Swift mirror: GRT04_TimeAgingCustodyTests.effectiveLevelHalvesEachHalfLifeAndFloors
/// — identical fixture (base 48, half-life 100s, floor 4) and identical
/// expected values 48/24/12/6/4, proving the two ports agree on the discrete
/// attenuation schedule.
#[test]
fn grt07a_effective_level_matches_swift_decay_schedule() {
    let t0 = 1_000_000.0_f64; // Apple reference seconds, decay-clock origin
    let policy = DecayPolicy { half_life_seconds: 100, started_at: t0, floor: 4 };
    assert_eq!(policy.effective_level(48, t0), 48, "t0: undecayed");
    assert_eq!(policy.effective_level(48, t0 + 100.0), 24, "one half-life: 24");
    assert_eq!(policy.effective_level(48, t0 + 200.0), 12, "two half-lives: 12");
    assert_eq!(policy.effective_level(48, t0 + 300.0), 6, "three half-lives: 6");
    assert_eq!(policy.effective_level(48, t0 + 400.0), 4, "floor clamps the residual");
    assert_eq!(policy.effective_level(48, t0 - 50.0), 48, "pre-start is undecayed");
}

/// GRT-07b: issuance + persisted read-back round-trips the decay policy.
///
/// Swift mirror: GRT04_TimeAgingCustodyTests.issueWithExplicitDecayFieldsPersistsPolicy.
/// A mode-4 grant issued with explicit decay fields decodes back from the store
/// carrying the same half-life, started_at, and floor in the dedicated columns.
#[test]
fn grt07b_issue_and_readback_round_trips_policy() {
    let (mut coord, h) = open_coord();
    let t0 = 1_000_000.0_f64;
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::TimeAging(DecayPolicy {
            half_life_seconds: 3600, started_at: t0, floor: 1,
        }),
        lifetime: GrantLifetime::Permanent,
        content_level: 48,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, scope_key } =
        coord.issue_grant(&h, opts, t0).expect("issue");
    // Mode 4 hands the scope key to the recipient (mode-2 derivation).
    assert!(scope_key.is_some(), "mode 4 returns the handed-over scope key");

    let store = coord.grant_store(&h).expect("store present");
    let stored = store.get(grant.id).expect("get").expect("row present");
    match &stored.grant.custody_mode {
        CustodyMode::TimeAging(p) => {
            assert_eq!(p.half_life_seconds, 3600);
            assert_eq!(p.floor, 1);
            assert_eq!(p.started_at, t0, "decay clock round-trips through the column");
        }
        other => panic!("decoded custody mode is not TimeAging: {other:?}"),
    }
}

/// GRT-07c: legacy `physicalDecay` token decodes (migrates) into TimeAging.
///
/// Swift mirror: GRT04_TimeAgingCustodyTests.legacyPhysicalDecayTokenDecodesIntoTimeAgingWithDefaults.
/// A row carrying the legacy mode-4 token with NO decay columns must decode with
/// documented defaults (30-day half-life, decay clock = issued_at, floor 0) —
/// never a CorruptRow.
#[test]
fn grt07c_legacy_physical_decay_token_decodes_with_defaults() {
    use std::collections::HashMap;
    // Build a text-dict row with the legacy physicalDecay token and no
    // decay_* columns. The issued_at ISO string is "2001-01-12T13:46:40Z"
    // which is Unix epoch second 979_307_200 (= Apple-ref 1_000_000 + offset
    // 978_307_200). The Rust port parses ISO-8601 to Unix epoch seconds.
    let issued_iso = "2001-01-12T13:46:40Z"; // Unix epoch: 979_307_200
    let mut row: HashMap<&str, &str> = HashMap::new();
    row.insert("id", "12345678-1234-1234-1234-123456789ABC");
    row.insert("grantee_id", "ABCDEF01-2345-6789-ABCD-EF0123456789");
    row.insert("custody_mode", "physicalDecay");
    row.insert("reshare", "none");
    row.insert("issued_at", issued_iso);

    let stored = genius_locus_kit::GrantStore::decode_row(&row)
        .expect("legacy physicalDecay row must decode, never CorruptRow");
    match &stored.grant.custody_mode {
        CustodyMode::TimeAging(p) => {
            assert_eq!(p.half_life_seconds, DecayPolicy::DEFAULT_HALF_LIFE_SECONDS);
            assert_eq!(p.floor, 0);
            // started_at defaults to issued_at (Unix epoch 979_307_200, within rounding).
            assert!((p.started_at - 979_307_200.0).abs() < 1.0,
                "legacy row defaults the decay clock to issued_at; got {}", p.started_at);
        }
        other => panic!("legacy physicalDecay did not decode into TimeAging: {other:?}"),
    }
}

/// GRT-07d: federation — a grant decayed to 0 (floor 0) refuses CustodyRefused.
///
/// Swift mirror: GRT04_TimeAgingCustodyTests.decayedToZeroFloorZeroRefusesCustody.
#[test]
fn grt07d_decayed_to_zero_floor_zero_refuses() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);
    let t0 = NOW_F64;

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::TimeAging(DecayPolicy {
            half_life_seconds: 100, started_at: t0, floor: 0,
        }),
        lifetime: GrantLifetime::Permanent,
        content_level: 32,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, t0).expect("issue");
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 1.0).expect("set_budget");

    // t0 + 1000 (ten half-lives): effective level is 0 → refuse.
    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        t0 + 1000.0,
        NOW + 1000,
    );
    match result {
        Err(GeniusLocusKitError::CrossEstateReadRefused { reason, .. }) => {
            assert_eq!(reason, FederatedReadRefusalReason::CustodyRefused,
                "decayed-to-zero grant refuses with CustodyRefused");
        }
        other => panic!("expected CustodyRefused, got {other:?}"),
    }
}

/// GRT-07e: federation — a mid-decay grant (positive floor) proceeds and the
/// budget debits, proving decay and budget compose.
///
/// Swift mirror: GRT04_TimeAgingCustodyTests.budgetDebitsWhileDecayAttenuates.
#[test]
fn grt07e_mid_decay_grant_proceeds_and_budget_debits() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);
    let t0 = NOW_F64;

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::TimeAging(DecayPolicy {
            half_life_seconds: 100, started_at: t0, floor: 1,
        }),
        lifetime: GrantLifetime::Permanent,
        content_level: 48,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, t0).expect("issue");
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 1.0).expect("set_budget");

    // Mid-decay read (one half-life) succeeds (floor 1 keeps the grant usable).
    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        t0 + 100.0,
        NOW + 100,
    );
    assert!(result.is_ok(), "mid-decay grant should proceed; got {:?}", result.err());

    let budget_after = coord.grant_store(&src).expect("store")
        .get(grant.id).expect("get").expect("row")
        .grant.inference_remaining_budget;
    assert!((budget_after - 0.99).abs() < 1e-9,
        "one read debits 0.01 regardless of decay state; got {budget_after}");
}
