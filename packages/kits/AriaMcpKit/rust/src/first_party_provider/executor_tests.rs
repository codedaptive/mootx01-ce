// codechi:test rit
use serde_json::json;
use uuid::Uuid;
use super::{call_test_support::{proposed_memory_for_host, with_host}, executor::execute};
use locus_kit::{adjectives::State, tunnel::Tunnel, tunnel_operational::TunnelLifecycle};
use crate::community_handler::{FirstPartyRecallExportability, FirstPartyRecallPolicy};
use serving_lib::JSONRPCError;
use locus_kit::adjectives::AdjectiveSensitivity;

macro_rules! restricted_mutation_refusal {
    ($( $case:ident: $tool:literal, $mutation:expr, $state:expr; )+) => {
        $(#[test]
        fn $case() {
            with_host(|host| {
                let id = proposed_memory_for_host(host, $state);
                let store = &host.registry.default.store;
                let before = store.get_drawer(&id).unwrap().unwrap();
                let mut arguments = json!({"memory_id": id});
                if let Some(mutation) = $mutation { arguments["mutation"] = json!(mutation); }
                let policy = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
                let result = execute(host, $tool, &arguments, Uuid::from_u128(1), policy).unwrap();
                assert_eq!(result["isError"], true, "{result}");
                assert_eq!(result["structuredContent"]["error"]["code"], "recall_policy_restricted");
                let after = store.get_drawer(&id).unwrap().unwrap();
                assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
                assert_eq!(after.is_user_confirmed(), before.is_user_confirmed());
                assert_eq!(result["structuredContent"]["error"]["message"], "The active recall policy does not permit this operation.");
            });
        })+
    };
}

restricted_mutation_refusal! {
    restricted_mutation_refusal_confirm: "moot_confirm_memory", None::<&str>, State::Pending;
    restricted_mutation_refusal_accept_update: "moot_update_memory", Some("accept"), State::Active;
    restricted_mutation_refusal_confirm_update: "moot_update_memory", Some("confirm"), State::Pending;
}

#[test]
fn restricted_mutation_refusal_review_tunnel() {
    with_host(|host| {
        let id = Uuid::new_v4().to_string();
        let tunnel = Tunnel::new(id.clone(), "Lab".into(), "source".into(), "Lab".into(), "target".into(),
            "supports".into(), "test".into(), crate::dispatch::wall_now()).with_lifecycle(TunnelLifecycle::Proposed);
        let store = &host.registry.default.store;
        store.add_tunnel(&tunnel).unwrap();
        let policy = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
        let result = execute(host, "moot_review_tunnel", &json!({"tunnel_id": id, "decision": "accept"}), Uuid::from_u128(1), policy).unwrap();
        assert_eq!(result["isError"], true, "{result}");
        assert_eq!(result["structuredContent"]["error"]["code"], "recall_policy_restricted");
        assert_eq!(store.get_tunnel(&id).unwrap().unwrap().lifecycle(), TunnelLifecycle::Proposed);
        assert_eq!(result["structuredContent"]["error"]["message"], "The active recall policy does not permit this operation.");
    });
}

#[test]
fn executor_rejects_unknown_provider_tool() {
    with_host(|host| {
        let result = execute(host, "moot_dream", &json!({}), Uuid::from_u128(1), FirstPartyRecallPolicy::NO_GRANT);
        assert_eq!(result, Err(JSONRPCError::new(-32601, "Method not found: moot_dream")));
    });
}

#[test]
fn executor_refuses_a_closed_estate() {
    with_host(|host| {
        host.registry.coord.lock().unwrap().close(&host.registry.default.handle).unwrap();
        let result = execute(host, "moot_memory_list", &json!({"wing":"main"}), Uuid::from_u128(1), FirstPartyRecallPolicy::NO_GRANT).unwrap();
        assert_eq!(result["isError"], true);
        assert_eq!(result["structuredContent"]["error"]["code"], "estate_unavailable");
    });
}

#[test]
fn executor_refuses_session_bound_to_another_estate() {
    with_host(|host| {
        let session = Uuid::from_u128(42);
        let actual = Uuid::from_bytes(host.registry.default.handle.estate_uuid);
        let other = if actual == Uuid::nil() { Uuid::from_u128(1) } else { Uuid::nil() };
        assert!(host.sessions.admit(session, other).is_some());
        let result = execute(host, "moot_memory_list", &json!({"wing":"main"}), session, FirstPartyRecallPolicy::NO_GRANT).unwrap();
        assert_eq!(result["isError"], true);
        assert_eq!(result["structuredContent"]["error"]["code"], "caller_mismatch");
    });
}

#[test]
fn executor_refuses_aggregate_reads_under_restrictive_policy() {
    with_host(|host| {
        let policy = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
        let result = execute(host, "moot_fact_search", &json!({}), Uuid::from_u128(1), policy).unwrap();
        assert_eq!(result["isError"], true);
        assert_eq!(result["structuredContent"]["error"]["code"], "recall_policy_restricted");
        assert_eq!(result["structuredContent"]["error"]["message"], "The active recall policy does not permit this operation.");
    });
}
