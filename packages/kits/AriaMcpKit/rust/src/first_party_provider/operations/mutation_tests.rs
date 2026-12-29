// codechi:test rit
use locus_kit::{adjectives::{AdjectiveSensitivity, State}, tunnel::Tunnel, tunnel_operational::TunnelLifecycle};
use crate::community_handler::{FirstPartyRecallExportability, FirstPartyRecallPolicy};
use crate::first_party_provider::validate_arguments;
use serde_json::json;
use uuid::Uuid;
use super::{mutation::run, super::call_test_support::{capture_memory, proposed_memory, with_call, with_call_under}};

macro_rules! restricted_policy_runs_as_provider {
    ($( $case:ident: $tool:literal, $mutation:expr, $state:expr; )+) => {
        $(#[test]
        fn $case() {
            let policy = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
            with_call_under(policy, $tool, |call| {
                let id = proposed_memory(call, $state);
                let mut arguments = json!({"memory_id": id});
                if let Some(mutation) = $mutation { arguments["mutation"] = json!(mutation); }
                let result = run(call, arguments.as_object().unwrap().clone()).unwrap();
                assert_eq!(result["isError"], true, "{result}");
                assert_eq!(result["structuredContent"]["error"]["code"], "invalid_argument");
                let drawer = call.host.registry.default.store.get_drawer(&id).unwrap().unwrap();
                assert_eq!(drawer.state(), $state);
                assert!(!drawer.is_user_confirmed());
            });
        })+
    };
}

restricted_policy_runs_as_provider! {
    restricted_policy_runs_as_provider_accept: "moot_update_memory", Some("accept"), State::Active;
    restricted_policy_runs_as_provider_confirm_update: "moot_update_memory", Some("confirm"), State::Pending;
    restricted_policy_runs_as_provider_confirm: "moot_confirm_memory", None::<&str>, State::Pending;
}

#[test]
fn manager_accepts_proposed_memory() {
    with_call("moot_update_memory", |call| {
        let id = proposed_memory(call, State::Active);
        let result = run(call, json!({"memory_id": id, "mutation": "accept"}).as_object().unwrap().clone());
        assert!(result.is_ok(), "accept must return an envelope: {result:?}");
        assert_eq!(result.unwrap()["isError"], false);
        assert_eq!(call.host.registry.default.store.get_drawer(&id).unwrap().unwrap().state(), State::Accepted);
    });
}

macro_rules! manager_confirms_proposed_memory {
    ($( $case:ident: $tool:literal, $mutation:expr; )+) => {
        $(#[test]
        fn $case() {
            with_call($tool, |call| {
                let id = proposed_memory(call, State::Pending);
                let mut arguments = json!({"memory_id": id});
                if let Some(mutation) = $mutation { arguments["mutation"] = json!(mutation); }
                let result = run(call, arguments.as_object().unwrap().clone());
                assert!(result.is_ok(), "confirm must return an envelope: {result:?}");
                assert_eq!(result.unwrap()["isError"], false);
                assert!(call.host.registry.default.store.get_drawer(&id).unwrap().unwrap().is_user_confirmed());
            });
        })+
    };
}

manager_confirms_proposed_memory! {
    manager_confirms_proposed_memory_direct: "moot_confirm_memory", None::<&str>;
    manager_confirms_proposed_memory_update: "moot_update_memory", Some("confirm");
}

#[test]
fn manager_accepts() {
    with_call("moot_review_tunnel", |call| {
        let id = Uuid::new_v4().to_string();
        let tunnel = Tunnel::new(id.clone(), "Lab".into(), "source".into(), "Lab".into(), "target".into(),
            "supports".into(), "test".into(), crate::dispatch::wall_now()).with_lifecycle(TunnelLifecycle::Proposed);
        let store = &call.host.registry.default.store;
        store.add_tunnel(&tunnel).unwrap();
        let result = run(call, json!({"tunnel_id": id, "decision": "accept"}).as_object().unwrap().clone());
        assert!(result.is_ok(), "review must return an envelope: {result:?}");
        assert_eq!(result.unwrap()["isError"], false);
        assert_eq!(store.get_tunnel(&id).unwrap().unwrap().lifecycle(), TunnelLifecycle::Active);
    });
}

#[test]
fn move_without_wing_refuses_a_bad_memory_id_as_every_mutation_does() {
    for memory_id in ["not-a-uuid", "{67e55044-10b1-426f-9247-bb680e5fe0c8}", "67e5504410b1426f9247bb680e5fe0c8"] {
        // `room` fills the move's exactly-one-of (location, room) group, which is checked before values.
        let moved = validate_arguments("moot_move_memory", json!({"memory_id": memory_id, "room": "new room"}).as_object().unwrap(), "1.3.0")
            .unwrap_err();
        let withdrawn = validate_arguments("moot_withdraw_memory", json!({"memory_id": memory_id}).as_object().unwrap(), "1.3.0")
            .unwrap_err();
        assert_eq!(moved.message, "Argument 'memory_id' must be a UUID string.", "{memory_id}");
        assert_eq!(moved, withdrawn, "{memory_id}");
    }
}

macro_rules! manager_links_with_first_party_identity {
    ($( $case:ident: $policy:expr; )+) => {
        $(#[test]
        fn $case() {
            with_call_under($policy, "moot_link_memories", |call| {
                let first = capture_memory(call, "first memory");
                let second = capture_memory(call, "second memory");
                let result = run(call, json!({"from_id": first, "to_id": second, "relationship": "supports"}).as_object().unwrap().clone());
                assert!(result.is_ok(), "link must return an envelope: {result:?}");
                let envelope = result.unwrap();
                assert_eq!(envelope["isError"], false, "{envelope}");
                let id = envelope["structuredContent"]["data"]["tunnel_id"].as_str().unwrap();
                let tunnel = call.host.registry.default.store.get_tunnel(id).unwrap().unwrap();
                assert_eq!(tunnel.added_by, "FirstPartyProvider");
            });
        })+
    };
}

manager_links_with_first_party_identity! {
    manager_links_with_first_party_identity_no_grant: FirstPartyRecallPolicy::NO_GRANT;
    manager_links_with_first_party_identity_narrowed: FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
}
