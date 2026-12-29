// codechi:test rit
//! Swift-authority first-content text vectors, through shipped renderers.
//! No fake constructs compact text or an MCP outcome.
use aria_mcp::v2::{core_memory::*, operation::V2OperationEffect, render::V2ResultMeta};
use serving_lib::JsonValue;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use moot_product_identity::settings::ProductSettings;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use crate::test_support;
use crate::scratch;

const INVENTORY: &[(&str, &[&str])] = &[
    ("reindex", &["empty", "populated"]), ("palace_import", &["empty"]),
    ("json_import", &["empty", "populated"]), ("file_dataset", &["default"]),
    ("dataset_query", &["default"]), ("dataset_stats", &["default"]),
    ("vault_status", &["default"]), ("vault_reconcile", &["ready", "applied"]),
    ("vault_import", &["default"]), ("vault_export", &["default"]),
    ("vault_job", &["running", "complete", "failed"]),
    ("memory_list", &["empty", "one", "page"]),
    ("memory_get", &["subject", "distilled", "full", "skim", "skim_multiple", "empty_subject", "empty_distilled", "empty_full"]),
    ("connection_search", &["empty", "one"]), ("connection_map", &["empty", "one"]), ("connection_proposals", &["empty", "one"]),
    ("file_fact", &["default"]), ("fact_search", &["empty", "one", "canonical_empty", "canonical_one"]),
    ("retire_fact", &["default"]), ("review_fact", &["accept", "decline"]),
    ("fact_timeline", &["empty", "one", "canonical_empty", "canonical_one"]),
    ("write_journal", &["default"]), ("read_journal", &["empty", "one"]),
    ("synthesize", &["default"]), ("migration_run", &["default"]),
    ("migration_confirm", &["default"]), ("federated_recall", &["default"]),
    ("recall_distilled", &["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"]),
    ("recall_vague", &["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"]),
    ("recall_walk", &["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"]),
];
fn vectors() -> Vec<Value> {
    let root: Value = serde_json::from_str(include_str!("../../Tests/Conformance/aria_v2_live_reply_text_parity.json")).unwrap();
    assert_eq!(root["version"], 1);
    let cases = root["cases"].as_array().unwrap().clone();
    let expected: BTreeSet<String> = INVENTORY.iter().flat_map(|(tool, variants)| variants.iter().map(move |variant| format!("{tool}.{variant}"))).collect();
    assert_eq!(cases.len(), 67); assert_eq!(expected.len(), 67); assert_eq!(INVENTORY.len(), 30);
    assert_eq!(cases.iter().map(|c| c["id"].as_str().unwrap().to_owned()).collect::<BTreeSet<_>>(), expected);
    assert_eq!(cases.iter().map(|c| c["tool"].as_str().unwrap().to_owned()).collect::<BTreeSet<_>>(), INVENTORY.iter().map(|(tool, _)| format!("moot_{tool}")).collect());
    for c in &cases {
        let tool = c["tool"].as_str().unwrap().strip_prefix("moot_").unwrap();
        let variant = c["variant"].as_str().unwrap();
        assert!(INVENTORY.iter().any(|(t, v)| *t == tool && v.contains(&variant)), "unknown variant: {c}");
        assert_eq!(c["id"], format!("{tool}.{variant}"));
    }
    cases
}
#[test]
fn fixture_inventory_is_exhaustive() { vectors(); }

fn check(c: &Value, response: Value) -> Result<(), String> {
    let missing = c["tool"] == "moot_memory_get" && c["variant"].as_str().unwrap().starts_with("empty_");
    if response["isError"] != missing { return Err(format!("unexpected result: {response}")); }
    if missing && response["structuredContent"]["error"]["code"] != "memory_not_found" { return Err(format!("wrong missing-memory refusal: {response}")); }
    if response["content"][0]["type"] != "text" { return Err(format!("no first text: {response}")); }
    let actual = response["content"][0]["text"].as_str().ok_or_else(|| format!("missing text: {response}"))?;
    let mut expected = c["text"].as_str().unwrap().to_owned();
    let data = &response["structuredContent"]["data"];
    let tool = c["tool"].as_str().unwrap(); let variant = c["variant"].as_str().unwrap();
    let rows_key = match tool {
        "moot_memory_list" => Some("memories"),
        "moot_connection_search" | "moot_connection_map" | "moot_connection_proposals" => Some("edges"),
        "moot_fact_search" | "moot_fact_timeline" => Some("facts"),
        "moot_read_journal" => Some("entries"),
        _ => None,
    };
    if let Some(key) = rows_key {
        let rows = data[key].as_array().ok_or_else(|| format!("missing {key}: {data}"))?;
        let count = if matches!(variant, "one" | "canonical_one" | "page") { 1 } else { 0 };
        if rows.len() != count { return Err(format!("expected {count} raw {key} rows, got {}: {data}", rows.len())); }
    }
    if expected.contains("{job_id}") {
        let id = data["job_id"].as_str().ok_or("missing job id")?;
        if uuid::Uuid::parse_str(id).map(|id| id.to_string()).ok().as_deref() != Some(id) { return Err(format!("noncanonical job id {id}")); }
        expected = expected.replace("{job_id}", id);
    }
    if expected.contains("{dense_wings}") {
        let report = &data["maintenance"];
        if c["variant"] == "populated" && report["lexicon_wing_count"].as_u64().unwrap_or(0) == 0 { return Err(format!("populated maintenance has no lexicons: {report}")); }
        for (token, key) in [("dense_wings", "rebuilt_wing_count"), ("lexicons", "lexicon_wing_count"), ("rooms_built", "topic_room_count"), ("rooms_owed", "owed_topic_room_count")] {
            let count = report[key].as_u64().ok_or_else(|| format!("missing {key}: {report}"))?;
            expected = expected.replace(&format!("{{{token}}}"), &count.to_string());
        }
    }
    if expected.contains('{') { return Err(format!("unresolved token {expected}")); }
    if actual != expected { return Err(format!("expected {expected:?}, actual {actual:?}")); }
    Ok(())
}

struct RawMemory { empty: bool }
impl V2CoreMemoryService for RawMemory {
    fn file_memory(&self, _: &V2MemoryOperationContext, _: &V2FileMemoryRequest) -> Result<V2FiledMemory, V2MemoryFailure> { panic!("get-only fake") }
    fn search_memories(&self, _: &V2MemoryOperationContext, _: &V2MemorySearchRequest) -> Result<V2MemorySearchResult, V2MemoryFailure> { panic!("get-only fake") }
    fn get_memories(&self, _: &V2MemoryOperationContext, request: &V2MemoryGetRequest) -> Result<Vec<V2Memory>, V2MemoryFailure> {
        if self.empty { return Ok(vec![]); }
        Ok(request.memory_ids.iter().map(|id| V2Memory {
            memory_id: *id, subject: Some("Subject".into()), content: Some("Content".into()), distilled: None, skim: None,
            placement: Some(V2Placement { wing: "Wing".into(), room: "Room".into() }),
            filed_at: Some("1970-01-01T00:00:00Z".into()), event_time: Some("1970-01-01T00:00:00Z".into()),
            state: None, trust: None, sensitivity: None, exportability: None, confirmation: None,
            lineage_id: Some(id.to_string()), tunnels: Some(vec![]),
            fetch: V2FetchReference { tool: MEMORY_GET_TOOL, arguments: V2FetchArguments { memory_id: id.to_string() } },
        }).collect())
    }
}
struct Admission;
impl V2MemoryClock for Admission { fn now_millis(&self) -> i64 { 0 } }
impl V2MemoryAuthorization for Admission { fn authorize(&self, _: V2CoreMemoryOperation, _: &V2MemoryOperationContext) -> Result<(), V2MemoryFailure> { Ok(()) } }
#[test]
fn memory_get_live_first_text() {
    let mut failures = Vec::new(); let mut checked = 0;
    for c in vectors().into_iter().filter(|c| c["tool"] == "moot_memory_get") {
        checked += 1;
        let variant = c["variant"].as_str().unwrap();
        let service = RawMemory { empty: variant.starts_with("empty_") };
        let sensitivity = aria_mcp::sensitivity_grant_ledger::SensitivityGrantLedger::new();
        let surfaced = aria_mcp::surfaced_recall_ledger::SurfacedRecallLedger::new();
        let deps = V2CoreMemoryDependencies { service: &service, authorization: &Admission, clock: &Admission,
            reference_expansion_limits: ReferenceExpansionLimits::from_settings(&ProductSettings::default()),
            sensitivity_ledger: &sensitivity, surfaced_recall_ledger: &surfaced, caller_identity: "test",
            meta: V2ResultMeta::incomplete("test", "test", V2OperationEffect::Read) };
        let depth = if variant == "skim_multiple" { "skim" } else { variant.strip_prefix("empty_").unwrap_or(variant) };
        let args = if variant == "skim_multiple" { json!({"memory_ids": ["bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", "cccccccc-cccc-4ccc-8ccc-cccccccccccc"], "depth": depth}) }
            else { json!({"memory_id": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", "depth": depth}) };
        match run_memory_get(&JsonValue::try_from(args).unwrap(), &deps) {
            Ok(response) => match check(&c, response) { Ok(()) => eprintln!("PASS {}", c["id"]), Err(e) => failures.push(format!("{}: {e}", c["id"])) },
            Err(e) => failures.push(format!("{}: harness/decoder {e:?}", c["id"])),
        }
    }
    assert_eq!(checked, 8);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn call(session: &test_support::SelectedV2Session, name: &str, args: Value) -> Result<Value, String> {
    let args: BTreeMap<String, JsonValue> = args.as_object().unwrap().iter().map(|(k,v)| (k.clone(), JsonValue::try_from(v.clone()).unwrap())).collect();
    session.call(name, &args).map_err(|e| format!("{e:?}"))
}
// slow: 16 selected-operation vectors include populated reindex/import and vault/dataset I/O (6.052 s solo).
#[test]
fn selected_live_first_text() {
    let mut failures = Vec::new(); let mut checked = 0;
    for c in vectors().into_iter().filter(|c| matches!(c["tool"].as_str().unwrap(),
        "moot_reindex" | "moot_palace_import" | "moot_json_import" | "moot_file_dataset" | "moot_dataset_query" | "moot_dataset_stats" | "moot_vault_status" | "moot_vault_reconcile" | "moot_vault_import" | "moot_vault_export" | "moot_memory_list")) {
        checked += 1;
        let result = selected(&c).and_then(|response| check(&c, response));
        match result { Ok(()) => eprintln!("PASS {}", c["id"]), Err(e) => failures.push(format!("{}: {e}", c["id"])) }
    }
    assert_eq!(checked, 16);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn recall_echo_live_first_text() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for c in vectors().into_iter().filter(|c| matches!(c["tool"].as_str().unwrap(),
        "moot_recall_distilled" | "moot_recall_vague" | "moot_recall_walk")) {
        checked += 1;
        let result = selected(&c).and_then(|response| check(&c, response));
        match result { Ok(()) => eprintln!("PASS {}", c["id"]), Err(error) => failures.push(format!("{}: {error}", c["id"])) }
    }
    assert_eq!(checked, 15);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
fn selected(c: &Value) -> Result<Value, String> {
    let populated = c["variant"] == "populated";
    let registry = if populated { aria_mcp::estate_registry::EstateRegistry::new_inmemory() } else { aria_mcp::estate_registry::EstateRegistry::new_inmemory_bare() };
    let session = test_support::SelectedV2Session::new(registry);
    let scratch = scratch::ScratchDir::new("live-text");
    let tool = c["tool"].as_str().unwrap();
    let path = scratch.path().to_string_lossy().into_owned();
    let mut args = json!({});
    match tool {
        "moot_reindex" => {
            if populated { for i in 0..3 { let r = call(&session, "moot_file_memory", json!({"content": format!("Harbour ferry navigation timetable passage {i}."), "subject": format!("Harbour {i}"), "location":"Inbox", "impatient":true}))?; if r["isError"] != false { return Err(format!("seed failed {r}")); } } }
        },
        "moot_recall_distilled" | "moot_recall_vague" | "moot_recall_walk" => {
            args = json!({"query":c["query"].as_str().ok_or("missing recall query")?, "limit":3});
            if c["variant"] != "echo_absent" { args["echo_query"] = json!(c["variant"] != "echo_false"); }
        },
        "moot_palace_import" => args = json!({"palace_path": path}),
        "moot_json_import" => {
            let records = if populated { (0..3).map(|i| json!({"id": format!("record{i}"), "content":format!("Harbour ferry navigation timetable {i}."), "event_time":"1970-01-01T00:00:00Z", "room":"Inbox", "exportability":"public"})).collect::<Vec<_>>() } else { vec![] };
            let seed = scratch.path().join("seed.json");
            std::fs::write(&seed, json!({"format_version":1,"name":"fixture","records":records}).to_string()).map_err(|e| e.to_string())?;
            args = json!({"path":seed.to_string_lossy()});
        },
        "moot_file_dataset" | "moot_dataset_query" | "moot_dataset_stats" => {
            let filing = json!({"name":"fixture","location":"Inbox","columns":[{"name":"value","type":"int"}],"rows":[{"value":1}]});
            args = if tool == "moot_file_dataset" { filing } else {
                let filed = call(&session, "moot_file_dataset", filing)?;
                if filed["isError"] != false { return Err(format!("dataset seed failed {filed}")); }
                json!({"dataset_id":filed["structuredContent"]["data"]["dataset_id"]})
            };
        },
        "moot_memory_list" => {
            let count = match c["variant"].as_str().unwrap() { "empty" => 0, "one" => 1, "page" => 2, other => panic!("unknown list variant {other}") };
            for i in 0..count { let r = call(&session,"moot_file_memory",json!({"content":format!("Content {i}"),"subject":format!("Subject {i}"),"location":"Inbox","impatient":true}))?; if r["isError"] != false { return Err(format!("memory seed failed {r}")); } }
            args = json!({"wing":"Agentic Memory"});
            if c["variant"] == "page" { args["limit"] = json!(1); }
        },
        "moot_vault_status" | "moot_vault_reconcile" | "moot_vault_import" | "moot_vault_export" => {
            args = json!({"vaultPath":path});
            if tool == "moot_vault_reconcile" {
                std::fs::create_dir_all(scratch.path().join(".moot")).map_err(|e| e.to_string())?;
                std::fs::write(scratch.path().join(".moot/export-manifest.json"), json!({"version":1,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}).to_string()).map_err(|e| e.to_string())?;
                args["apply"] = json!(c["variant"] == "applied");
            }
        },
        _ => panic!("unknown selected vector {c}"),
    }
    let response = call(&session, tool, args)?;
    if tool == "moot_memory_list" && c["variant"] == "page" {
        if !response["structuredContent"]["data"]["next_cursor"].is_string() { return Err(format!("page must have next cursor: {response}")); }
    }
    Ok(response)
}

// 21 independently seeded knowledge/journal vectors exercise the shipped renderers.
#[test]
fn knowledge_journal_live_first_text() {
    let mut failures = Vec::new(); let mut checked = 0;
    for c in vectors().into_iter().filter(|c| matches!(c["tool"].as_str().unwrap(),
        "moot_connection_search" | "moot_connection_map" | "moot_connection_proposals" | "moot_file_fact" | "moot_fact_search" | "moot_retire_fact" | "moot_review_fact" | "moot_fact_timeline" | "moot_write_journal" | "moot_read_journal")) {
        checked += 1;
        match knowledge(&c).and_then(|r| check(&c, r)) { Ok(()) => eprintln!("PASS {}", c["id"]), Err(e) => failures.push(format!("{}: {e}", c["id"])) }
    }
    assert_eq!(checked, 21);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
fn knowledge(c: &Value) -> Result<Value, String> {
    let session = test_support::SelectedV2Session::new(aria_mcp::estate_registry::EstateRegistry::new_inmemory_bare());
    let tool = c["tool"].as_str().unwrap(); let variant = c["variant"].as_str().unwrap();
    let fact_id = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
    let one = variant.ends_with("one");
    let filed = call(&session, "moot_file_memory", json!({"content":"Content", "subject":"Subject", "location":"Inbox", "impatient":true, "exportability":"public"}))?;
    if filed["isError"] != false { return Err(format!("source seed failed {filed}")); }
    let source = filed["structuredContent"]["data"]["memory_id"].as_str().ok_or("source id")?;
    if one || matches!(tool, "moot_retire_fact" | "moot_review_fact") {
        let mut fact = locus_kit::kg_fact::KGFact::new(fact_id.into(), "s".into(), "p".into(), "o".into(), source.into(), 0);
        if tool == "moot_review_fact" { fact.operational_bitmap |= locus_kit::kg_fact::KGFact::PROVISIONAL_MASK; }
        if variant.starts_with("canonical_") {
            use sha2::Digest;
            fact.source_digest = format!("{:x}", sha2::Sha256::digest(b"Content"));
        }
        session.default.store.add_kg_fact(&fact).map_err(|e| format!("{e:?}"))?;
        if variant.starts_with("canonical_") {
            let value = serde_json::from_value(json!({"catalogID":fact_extraction_kit::FactShapeCatalog::CATALOG_ID,"catalogDigest":fact_extraction_kit::FactShapeCatalog::DIGEST,"shapeID":"work","predicateID":"works_at","valueType":"text","normalizedValue":"o","assertionKind":0,"polarity":"positive","modality":"factual","payloadVersion":1})).map_err(|e| e.to_string())?;
            let storage = session.default.store.storage().ok_or("storage")?;
            storage.migrate(&locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration()).map_err(|e| format!("{e:?}"))?;
            locus_kit::fact_enumeration::FactCanonicalValueStore::insert(&*storage.row_store(), fact_id, &value).map_err(|e| format!("{e:?}"))?;
        }
    }
    if one && matches!(tool, "moot_connection_search" | "moot_connection_map" | "moot_connection_proposals") {
        let mut tunnel = locus_kit::tunnel::Tunnel::new(fact_id.into(), "Agentic Memory".into(), "Inbox".into(), "Agentic Memory".into(), "Inbox".into(), "references".into(), "test".into(), 0);
        tunnel.source_drawer_id = Some(source.into()); tunnel.target_drawer_id = Some(source.into());
        if tool == "moot_connection_proposals" { tunnel = tunnel.with_lifecycle(locus_kit::tunnel_operational::TunnelLifecycle::Proposed); }
        session.default.store.add_tunnel(&tunnel).map_err(|e| format!("{e:?}"))?;
    }
    if one && tool == "moot_read_journal" { let r = call(&session, "moot_write_journal", json!({"content":"entry"}))?; if r["isError"] != false { return Err(format!("journal seed {r}")); } }
    let mut args = match tool {
        "moot_connection_search" | "moot_connection_map" => json!({"memory_id":source}),
        "moot_connection_proposals" => json!({}),
        "moot_file_fact" => json!({"subject":"s","predicate":"p","object":"o"}),
        "moot_fact_search" => json!({}),
        "moot_retire_fact" => json!({"fact_id":fact_id}),
        "moot_review_fact" => json!({"fact_id":fact_id,"decision":variant}),
        "moot_fact_timeline" => json!({"subject":"s"}),
        "moot_write_journal" => json!({"content":"entry"}),
        "moot_read_journal" => json!({}),
        _ => panic!("unknown knowledge case {c}"),
    };
    if variant.starts_with("canonical_") { args["source_states"] = json!(["current"]); }
    call(&session, tool, args)
}

#[test]
fn synthesize_live_first_text() {
    let c = vectors().into_iter().find(|c| c["id"] == "synthesize.default").unwrap();
    let mut registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory();
    registry.default.estate_id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".parse().unwrap();
    let session = test_support::SelectedV2Session::new(registry);
    let response = call(&session, "moot_synthesize", json!({"query":"grounded"})).unwrap();
    if let Err(error) = check(&c, response) { panic!("{}: {error}", c["id"]); }
}
