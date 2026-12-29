// codechi:test rit
    use super::*;

    // Scope of this module's claim. The vault-job vectors (vault_job_live_first_text)
    // call vault_lifecycle_route and render::success directly, and the three
    // orchestration vectors (orchestration_live_first_text) call render_orchestration
    // with a hard-coded estate id. Both groups call the private formatter or renderer,
    // not the selected dispatcher, so neither exercises ToolDispatcher admission or
    // egress. The synchronous Rust ledger cannot produce running or failed vault jobs,
    // so those vectors pin the operation-owned first text line only.

    // Raw typed job records reach the same private formatter used by selected
    // dispatch. The synchronous Rust ledger cannot host running/failed jobs.
    #[test]
    fn vault_job_live_first_text() {
        use crate::v2::data_mobility::{V2DataMobilityResult, V2VaultJobResult, V2VaultJobTerminal};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../Tests/Conformance/aria_v2_live_reply_text_parity.json")).unwrap();
        let meta = crate::v2::render::V2ResultMeta::incomplete("test", "test", crate::v2::operation::V2OperationEffect::Read);
        let mut failures = Vec::new(); let mut states = std::collections::BTreeSet::new();
        for case in fixture["cases"].as_array().unwrap().iter().filter(|c| c["tool"] == "moot_vault_job") {
            let state = case["variant"].as_str().unwrap();
            assert!(matches!(state, "running" | "complete" | "failed")); assert!(states.insert(state));
            let job_id = uuid::Uuid::new_v4();
            let result = V2DataMobilityResult::VaultJob(V2VaultJobResult {
                job_id, kind: "export".into(), vault: "/fixture".into(), status: state.into(), elapsed_millis: 0,
                terminal: if state == "complete" { Some(V2VaultJobTerminal::Exported { note_count: 1, exported_at: "1970-01-01T00:00:00Z".into() }) } else { None },
            });
            let route = vault_lifecycle_route::vault_lifecycle_route(&result);
            let (data, text) = route.reply(&serde_json::json!({"job_id": job_id.to_string()}), vault_lifecycle_data(result));
            assert_eq!(data["status"], state);
            let response = crate::v2::render::success("moot_vault_job", &data, &meta, &text).unwrap();
            let id = response["structuredContent"]["data"]["job_id"].as_str().unwrap();
            assert_eq!(uuid::Uuid::parse_str(id).unwrap().to_string(), id);
            let expected = case["text"].as_str().unwrap().replace("{job_id}", id);
            let actual = response["content"][0]["text"].as_str().unwrap();
            if actual != expected { failures.push(format!("{}: expected {expected:?}, actual {actual:?}", case["id"])); }
        }
        assert_eq!(states, std::collections::BTreeSet::from(["running", "complete", "failed"]));
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    // These three operations share the shipped private orchestration renderer.
    // Raw serializable provider data is sufficient here: no fake supplies text.
    #[test]
    fn orchestration_live_first_text() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../Tests/Conformance/aria_v2_live_reply_text_parity.json")).unwrap();
        let meta = crate::v2::render::V2ResultMeta::incomplete("test", "test", crate::v2::operation::V2OperationEffect::Read);
        let mut failures = Vec::new(); let mut tools = std::collections::BTreeSet::new();
        for case in fixture["cases"].as_array().unwrap().iter().filter(|c| matches!(c["tool"].as_str().unwrap(), "moot_migration_run" | "moot_migration_confirm" | "moot_federated_recall")) {
            let tool = case["tool"].as_str().unwrap(); assert!(tools.insert(tool)); assert_eq!(case["variant"], "default");
            use crate::v2::orchestration::{V2MigrationData, V2MigrationConfirmationData, V2FederatedSearchData};
            let estate_id = uuid::Uuid::parse_str("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa").unwrap();
            let fact_id = uuid::Uuid::parse_str("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb").unwrap();
            let response = match tool {
                "moot_migration_run" => render_orchestration(tool, &serde_json::json!({}), estate_id, Ok(V2MigrationData { reports: vec![], winner_branch_id: Some(fact_id), winner_plan_name: Some("flat".into()), rankings: vec![], disqualified: vec![] }), &meta),
                "moot_migration_confirm" => render_orchestration(tool, &serde_json::json!({"winner_branch_id": fact_id.to_string(), "discard_branch_ids": []}), estate_id, Ok(V2MigrationConfirmationData { status: "promoted", promoted_branch_id: Some(fact_id), discarded_branch_ids: vec![], discard_outcomes: vec![] }), &meta),
                "moot_federated_recall" => render_orchestration(tool, &serde_json::json!({}), estate_id, Ok(V2FederatedSearchData { source_estate_id: fact_id, requester_estate_id: estate_id, grant_id: fact_id, results: vec![] }), &meta),
                _ => unreachable!(),
            }.unwrap();
            let actual = response["content"][0]["text"].as_str().unwrap(); let expected = case["text"].as_str().unwrap();
            if actual != expected { failures.push(format!("{}: expected {expected:?}, actual {actual:?}", case["id"])); }
        }
        assert_eq!(tools.len(), 3);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
