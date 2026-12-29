// codechi:test rit
//! Tests of federated search: source aggregation refusal and the registered
//! peer's grant receipt.
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use crate::v2::orchestration::{V2FederatedSearchRequest, V2OrchestrationFailure, V2OrchestrationProvider};

use super::test_support::TEST_NOW_MILLIS;
use super::SelectedOrchestrationLower;

#[test]
fn federation_refuses_multiple_sources_until_the_v2_dto_can_aggregate_them() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.register_inmemory("second");
    registry.register_inmemory("third");
    let selected = registry.default.estate_id;
    let lower = SelectedOrchestrationLower::new(&registry);

    assert_eq!(
        lower.federated_search(
            V2FederatedSearchRequest {
                requester_estate_id: None,
                filter: None,
                limit: None,
                ordering: None,
                hydration_level: None,
            },
            selected,
            TEST_NOW_MILLIS,
        ),
        Err(V2OrchestrationFailure::FederatedAggregationRequired)
    );
}

#[test]
fn federation_returns_the_registered_peer_grant_receipt() {
    use genius_locus_kit::{CustodyMode, GrantLifetime, GrantOptions, GrantScope, ReSharePermission};

    let mut registry = EstateRegistry::new_inmemory();
    let source_estate_id = registry.register_inmemory_with(
        "v2-federation-peer", crate::estate_registry::EstateOpening::REGISTERED);
    let requester = registry.default.handle;
    let source = registry
        .extras
        .get(&source_estate_id)
        .expect("registered peer must remain in the estate registry")
        .handle;
    let grant_id = {
        let mut coordinator = registry.coord.lock().expect("in-memory coordinator lock");
        let grant = coordinator
            .issue_grant(
                &source,
                GrantOptions {
                    grantee_estate_id: Uuid::from_bytes(requester.estate_uuid),
                    scope: GrantScope::WholeEstate,
                    custody_mode: CustodyMode::Mediated,
                    lifetime: GrantLifetime::Permanent,
                    content_level: 0,
                    re_share_permission: ReSharePermission::None,
                },
                0.0,
            )
            .expect("registered peer grant must issue");
        coordinator
            .grant_store_mut(&source)
            .expect("registered peer grant store")
            .set_budget(grant.grant.id, 1.0)
            .expect("grant budget must be provisioned");
        grant.grant.id
    };
    let lower = SelectedOrchestrationLower::new(&registry);

    let data = lower
        .federated_search(
            V2FederatedSearchRequest {
                requester_estate_id: None,
                filter: None,
                limit: None,
                ordering: None,
                hydration_level: None,
            },
            registry.default.estate_id,
            TEST_NOW_MILLIS,
        )
        .expect("a registered peer's active grant must admit typed federation");

    assert_eq!(data.source_estate_id, Uuid::from_bytes(source.estate_uuid));
    assert_eq!(data.requester_estate_id, Uuid::from_bytes(requester.estate_uuid));
    assert_eq!(data.grant_id, grant_id);
}
