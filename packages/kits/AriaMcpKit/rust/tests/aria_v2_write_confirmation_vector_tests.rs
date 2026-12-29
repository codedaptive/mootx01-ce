// codechi:test rit
use std::collections::BTreeSet;

use aria_mcp::v2::write_confirmation::{
    V2ContradictionConfirmation, V2DataMobilityConfirmation, V2DreamConfirmation,
    V2FactFilingConfirmation, V2FileMemoryConfirmation, V2JournalWriteConfirmation,
    V2MaintenanceReply, V2MemoryMutationConfirmation, V2MigrationConfirmation,
    V2SettingSetConfirmation, V2WriteConfirmation,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Vector {
    tool: String,
    #[serde(rename = "case")]
    name: String,
    arguments: Value,
    server: Value,
    data: Value,
    text: String,
    no_echo: Vec<String>,
}

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Vector>,
}

fn vectors() -> Vec<Vector> {
    serde_json::from_str::<Fixture>(include_str!(
        "../../Tests/Conformance/aria_v2_write_confirmation_vectors.json"
    ))
    .unwrap()
    .cases
}

#[test]
fn covers_all_write_operations() {
    let operations: BTreeSet<_> = [
        "moot_confirm_memory", "moot_dream", "moot_erase_memory", "moot_fact_quality_level_set",
        "moot_file_dataset", "moot_file_fact", "moot_file_memory", "moot_hunt_contradictions",
        "moot_jev_judge_set", "moot_json_import", "moot_link_memories", "moot_migration_confirm",
        "moot_migration_run", "moot_monitoring_set", "moot_move_memory", "moot_palace_import",
        "moot_propose_contradictions", "moot_recall_candidate_pick_set", "moot_recall_effort_set",
        "moot_reclassify_fdc", "moot_reindex", "moot_retire_fact", "moot_review_fact",
        "moot_review_tunnel", "moot_update_memory", "moot_vault_export", "moot_vault_import",
        "moot_vault_reconcile", "moot_withdraw_memory", "moot_write_journal",
    ].into_iter().collect();
    let cases = vectors();
    assert_eq!(cases.iter().map(|v| v.tool.as_str()).collect::<BTreeSet<_>>(), operations);
    assert_eq!(cases.iter().map(|v| v.name.as_str()).collect::<BTreeSet<_>>().len(), cases.len(), "case names must be unique");
}

fn confirmation(v: &Vector) -> Option<V2WriteConfirmation> {
    let (arguments, server) = (&v.arguments, &v.server);
    Some(match v.tool.as_str() {
        "moot_confirm_memory" => V2MemoryMutationConfirmation::confirm(arguments, server),
        "moot_dream" => V2DreamConfirmation::render(arguments, server),
        "moot_erase_memory" => V2MemoryMutationConfirmation::erase(arguments, server),
        "moot_fact_quality_level_set" => V2SettingSetConfirmation::fact_quality_level(arguments, server),
        "moot_file_dataset" => V2DataMobilityConfirmation::file_dataset(arguments, server),
        "moot_file_fact" => V2FactFilingConfirmation::file(arguments, server),
        "moot_file_memory" => V2FileMemoryConfirmation::file(arguments, server),
        "moot_hunt_contradictions" => V2ContradictionConfirmation::hunt(arguments, server),
        "moot_jev_judge_set" => V2SettingSetConfirmation::jev_judge(arguments, server),
        "moot_json_import" => V2DataMobilityConfirmation::json_import(arguments, server),
        "moot_link_memories" => V2MemoryMutationConfirmation::link(arguments, server),
        "moot_migration_confirm" => V2MigrationConfirmation::confirm(arguments, server),
        "moot_migration_run" => V2MigrationConfirmation::run(arguments, server),
        "moot_monitoring_set" => V2SettingSetConfirmation::monitoring(arguments, server),
        "moot_move_memory" => V2MemoryMutationConfirmation::move_memory(arguments, server),
        "moot_palace_import" => V2DataMobilityConfirmation::palace_import(arguments, server),
        "moot_propose_contradictions" => V2ContradictionConfirmation::propose(arguments, server),
        "moot_recall_candidate_pick_set" => V2SettingSetConfirmation::candidate_pick(arguments, server),
        "moot_recall_effort_set" => V2SettingSetConfirmation::effort(arguments, server),
        "moot_reclassify_fdc" => V2DataMobilityConfirmation::reclassify(arguments, server),
        "moot_reindex" => V2MaintenanceReply::reindex(arguments, server),
        "moot_retire_fact" => V2FactFilingConfirmation::retire(arguments, server),
        "moot_review_fact" => V2FactFilingConfirmation::review(arguments, server),
        "moot_review_tunnel" => V2MemoryMutationConfirmation::review(arguments, server),
        "moot_update_memory" => V2MemoryMutationConfirmation::update(arguments, server),
        "moot_vault_export" => V2DataMobilityConfirmation::vault_export(arguments, server),
        "moot_vault_import" => V2DataMobilityConfirmation::vault_import(arguments, server),
        "moot_vault_reconcile" => V2DataMobilityConfirmation::vault_reconcile(arguments, server),
        "moot_withdraw_memory" => V2MemoryMutationConfirmation::withdraw(arguments, server),
        "moot_write_journal" => V2JournalWriteConfirmation::write(arguments, server),
        _ => return None,
    })
}

fn strings<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => found.push(text),
        Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        Value::Object(fields) => fields.values().for_each(|item| strings(item, found)),
        _ => (),
    }
}

#[test]
fn reply_conforms() {
    let mut failures = Vec::new();
    for v in vectors() {
        let Some(result) = confirmation(&v) else {
            failures.push(format!("{}: unknown tool {}", v.name, v.tool));
            continue;
        };
        if result.data != v.data {
            failures.push(format!("{}: data expected {}, got {}", v.name, v.data, result.data));
        }
        if result.text != v.text {
            failures.push(format!("{}: text expected {:?}, got {:?}", v.name, v.text, result.text));
        }
        let serialized = json!({"data": result.data, "text": result.text}).to_string();
        for key in &v.no_echo {
            let mut nodes = vec![&v.arguments];
            for part in key.split('.') {
                let array = part.ends_with("[]");
                let name = part.strip_suffix("[]").unwrap_or(part);
                nodes = nodes.into_iter().filter_map(|node| node.get(name)).flat_map(|value| {
                    if array { value.as_array().map(|items| items.iter().collect()).unwrap_or_default() }
                    else { vec![value] }
                }).collect();
            }
            let mut values = Vec::new();
            for node in nodes { strings(node, &mut values); }
            if values.is_empty() {
                failures.push(format!("{}: no string values in no_echo argument {key}", v.name));
            }
            for value in values {
                if value.is_empty() {
                    failures.push(format!("{}: empty string in no_echo argument {key}", v.name));
                } else if serialized.contains(value) {
                    failures.push(format!("{}: echoed argument {key}: {value:?}", v.name));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
