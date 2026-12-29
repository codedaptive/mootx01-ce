// codechi:test rit
// Past 150 lines: its four tests (the federated withheld-count test and the three GRT-05 custody tests) run 28 to 48 lines each, moved whole.

use genius_locus_kit::{CustodyMode, FederatedReadRefusalReason, GeniusLocusKitError, GrantLifetime, GrantOptions, GrantScope, IssueGrantResult, ReSharePermission};
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{NOW, NOW_F64, open_two_estate_coord};

// ---------------------------------------------------------------------------
// GRT-05 — CustodyMode enforcement on federated_recall
//
// Mirrors Swift CrossEstateFederationTests tests 15, 16, 17 (mode-1, mode-2,
// mode-4). Each test opens two estates, issues a grant with the relevant
// custody mode, then calls federated_recall and asserts the correct outcome.
//
// The Rust coordinator is single-threaded so &mut self serialises all reads.
// ---------------------------------------------------------------------------

#[test]
fn federated_withheld_count_includes_only_grant_authorized_candidates() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let (mut coord, source, requester) = open_two_estate_coord();
    let options = GrantOptions {
        grantee_estate_id: Uuid::from_bytes(requester.estate_uuid),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 48,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } = coord
        .issue_grant(&source, options, NOW_F64)
        .expect("issue grant");
    coord.grant_store_mut(&source).expect("store")
        .set_budget(grant.id, 1.0).expect("set budget");

    let normal = coord.capture(&source, CaptureFrame::new(
        "authorized normal", CaptureChannel::Typed, "withheld", LatticeAnchor::udc("001"),
        "withheld-tests", "test-v1"), NOW).expect("capture normal");
    let mut restricted_frame = CaptureFrame::new(
        "authorized restricted", CaptureChannel::Typed, "withheld", LatticeAnchor::udc("001"),
        "withheld-tests", "test-v1");
    restricted_frame.sensitivity = AdjectiveSensitivity::Restricted;
    let restricted = coord.capture(&source, restricted_frame, NOW + 1)
        .expect("capture restricted");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]), &source, &requester,
        NOW_F64 + 1.0, NOW + 1,
    ).expect("federated recall");
    assert!(result.drawers.iter().any(|drawer| drawer.id == normal.id));
    assert!(!result.drawers.iter().any(|drawer| drawer.id == restricted.id));
    assert_eq!(result.withheld_by_sensitivity, 1,
        "only the authorized source's restricted primary row is counted");
}

/// GRT-05a: mode-1 (Mediated) — vault holds key → federated_recall succeeds.
///
/// Swift mirror: CrossEstateFederationTests test 15
/// `mediatedGrantVaultHoldsKeyAllowsRead`
#[test]
fn grt05a_mode1_vault_holds_key_allows_recall() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::Mediated,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    // Issue with budget > 0 so the budget gate passes.
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    // Set budget to 1.0 directly via the store so the budget gate passes.
    coord.grant_store_mut(&src)
        .expect("store")
        .set_budget(grant.id, 1.0)
        .expect("set_budget");

    // Vault holds the key (issue_grant loaded it for mode 1).
    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    assert!(
        result.is_ok(),
        "mode-1 with vault key should succeed; got {:?}", result.err()
    );
}

/// GRT-05b: mode-1 (Mediated) — vault key removed → CustodyRefused.
///
/// Swift mirror: CrossEstateFederationTests implicit via test 15 / physicalDecay analogy.
/// Spec Appendix B.1: "every read is a live request to the substrate".
/// If the vault no longer holds the key the read must refuse.
#[test]
fn grt05b_mode1_vault_key_missing_refuses() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::Mediated,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 1.0).expect("set_budget");

    // Simulate vault key loss: revoke from vault only (revoke the grant then
    // re-insert an active copy without the vault key).
    // Easiest: reload the vault without the key by removing and re-opening.
    // Instead, use revoke_grant which also removes the vault key, then insert
    // a fresh store entry manually.
    // Simpler approach: drop and re-open the estate so the vault is empty,
    // then reinsert the grant into the store manually.
    // Actually: the coordinator's `close` + `reopen` is complex in tests.
    // The clean path: remove the vault key explicitly via `remove_scope_key`.
    coord.scope_vault_mut(&src)
        .expect("vault")
        .remove_scope_key(grant.id);

    // budget is still > 0 but vault key is gone
    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    let err = result.expect_err("mode-1 with missing vault key must refuse");
    assert_eq!(
        err,
        GeniusLocusKitError::CrossEstateReadRefused {
            source: Uuid::from_bytes(src.estate_uuid),
            requester: Uuid::from_bytes(req.estate_uuid),
            reason: FederatedReadRefusalReason::CustodyRefused,
        },
        "mode-1 with missing vault key must refuse with CustodyRefused"
    );
}

/// GRT-05c: mode-2 (HandedOver) — no vault check; succeeds within window.
///
/// Swift mirror: CrossEstateFederationTests test 16
/// `handedOverGrantAllowsReadWithinWindow`
#[test]
fn grt05c_mode2_handed_over_allows_recall_within_window() {
    let (mut coord, src, req) = open_two_estate_coord();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    let opts = GrantOptions {
        grantee_estate_id: requester_uuid,
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&src, opts, NOW_F64).expect("issue");
    coord.grant_store_mut(&src).expect("store").set_budget(grant.id, 1.0).expect("set_budget");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64 + 1.0,
        NOW + 1,
    );
    assert!(
        result.is_ok(),
        "mode-2 within window should succeed; got {:?}", result.err()
    );
}
