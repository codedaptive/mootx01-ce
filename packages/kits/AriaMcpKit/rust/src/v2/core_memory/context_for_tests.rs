// codechi:test zit
use super::context_for::context_for;
use super::{V2CeilingSource, V2Sensitivity};
use super::test_support::Harness;

#[test]
fn live_grant_source_takes_a_live_secret_grants_tier_and_id() {
    let harness = Harness::new();
    harness.ledger.grant_secret(1_000);
    let minted = harness.minted_grant_id();
    assert!(minted.is_some());
    let context = context_for(None, &harness.dependencies(), V2CeilingSource::LiveGrant);
    assert_eq!(context.sensitivity_ceiling, Some(V2Sensitivity::Secret));
    assert_eq!(context.grant_id, minted);
}

#[test]
fn live_grant_source_takes_a_live_restricted_grants_tier_and_id() {
    let harness = Harness::new();
    harness.ledger.grant_restricted(1_000);
    let minted = harness.minted_grant_id();
    assert!(minted.is_some());
    let context = context_for(None, &harness.dependencies(), V2CeilingSource::LiveGrant);
    assert_eq!(context.sensitivity_ceiling, Some(V2Sensitivity::Restricted));
    assert_eq!(context.grant_id, minted);
}

#[test]
fn live_grant_source_with_no_grant_has_no_ceiling_and_no_grant() {
    let harness = Harness::new();
    let context = context_for(None, &harness.dependencies(), V2CeilingSource::LiveGrant);
    assert_eq!(context.sensitivity_ceiling, None);
    assert_eq!(context.grant_id, None);
}

#[test]
fn fixed_source_ignores_a_live_grant() {
    let harness = Harness::new();
    harness.ledger.grant_secret(1_000);
    let context = context_for(None, &harness.dependencies(), V2CeilingSource::Fixed(Some(V2Sensitivity::Elevated)));
    assert_eq!(context.sensitivity_ceiling, Some(V2Sensitivity::Elevated));
    assert_eq!(context.grant_id, None);
}
