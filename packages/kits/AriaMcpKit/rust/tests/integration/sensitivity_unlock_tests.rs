// codechi:test zit
use crate::dispatch_support::args;
use crate::test_support::SelectedV2Session;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use std::collections::BTreeMap;

#[test]
fn restricted_drawer_grant_makes_it_visible_in_search() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    session.call(
        "moot_file_memory",
        &args![
            "content" => "unlock-marker-restricted classified briefing",
            "subject" => "unlock-marker-restricted classified briefing",
            "location" => "vault/plans",
            "wing" => "unlock-search-wing",
            "sensitivity" => "restricted",
            "impatient" => true
        ],
    ).expect("file_memory must succeed");

    let before = session.call(
        "moot_memory_search",
        &args!["query" => "unlock-marker-restricted", "wing" => "unlock-search-wing"],
    ).expect("dispatch must not throw");
    assert!(
        !before["structuredContent"]["data"]["results"].as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["subject"] == "unlock-marker-restricted classified briefing")),
        "without a grant the restricted drawer must never appear; got: {before:?}"
    );

    session.unlock("restricted");
    let after = session.call(
        "moot_memory_search",
        &args!["query" => "unlock-marker-restricted", "wing" => "unlock-search-wing"],
    ).expect("dispatch must not throw");
    assert!(
        after["structuredContent"]["data"]["results"].as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["subject"] == "unlock-marker-restricted classified briefing")),
        "with a live restricted grant the drawer must appear; got: {after:?}"
    );
}

#[test]
fn restricted_drawer_grant_makes_it_found_by_id() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let filed = session.call(
        "moot_file_memory",
        &args![
            "content" => "unlock-get-marker restricted content body",
            "subject" => "unlock-get-marker restricted content body",
            "location" => "vault/plans",
            "sensitivity" => "restricted"
        ],
    ).expect("file_memory must succeed");
    let drawer_id = filed["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("v2 file_memory must return memory_id")
        .to_owned();

    let before = session.call(
        "moot_memory_get", &args!["memory_id" => drawer_id.clone()],
    ).expect("an unavailable drawer is a v2 tool response");
    assert_eq!(
        before["structuredContent"]["error"]["code"],
        serde_json::json!("memory_not_found"),
        "without a grant, moot_memory_get must report not-found: {before:?}"
    );

    session.unlock("restricted");
    let after = session.call(
        "moot_memory_get", &args!["memory_id" => drawer_id],
    ).expect("with a live grant, moot_memory_get must find the drawer");
    assert_eq!(
        after["structuredContent"]["data"]["memories"].as_array().map(Vec::len),
        Some(1),
        "with a live grant, moot_memory_get must find the drawer: {after:?}"
    );
}

#[test]
fn restricted_search_hit_under_grant_emits_one_audit_entry() {
    use genius_locus_kit::audit::{EntryUUID, UnifiedAuditVerb};

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let filed = session.call(
        "moot_file_memory",
        &args![
            "content" => "audit-search-marker restricted content",
            "subject" => "audit-search-marker restricted content",
            "location" => "vault/plans",
            "wing" => "audit-search-wing",
            "sensitivity" => "restricted",
            "impatient" => true
        ],
    ).expect("file_memory must succeed");
    let filed_id = filed["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("v2 file_memory must return memory_id")
        .to_owned();

    let granted_at = session.unlock("restricted");
    let result = session.call(
        "moot_memory_search", &args!["query" => "audit-search-marker", "wing" => "audit-search-wing"],
    ).expect("dispatch must not throw");
    assert_eq!(
        result["structuredContent"]["data"]["results"][0]["memory_id"].as_str().map(str::to_ascii_lowercase),
        Some(filed_id.to_ascii_lowercase()),
        "the restricted drawer must be the first search hit; got: {result:?}"
    );

    let coord = session.coord.lock().unwrap();
    let log = coord.audit_log(&session.default.handle).expect("audit log");
    let entries: Vec<_> = log.ordered_entries().into_iter()
        .filter(|e| e.verb == UnifiedAuditVerb::SensitivityReadUnderGrant)
        .collect();
    assert_eq!(entries.len(), 1, "exactly one read-under-grant entry after one qualifying search hit");
    assert_eq!(entries[0].field_path, "restricted");
    assert_eq!(
        entries[0].row_id,
        EntryUUID(uuid::Uuid::parse_str(&filed_id).unwrap().as_u128().to_be_bytes())
    );
    assert!(entries[0].hlc.physical_time >= granted_at);
}

#[test]
fn restricted_drawer_read_without_grant_does_not_emit_audit_entry() {
    use genius_locus_kit::audit::UnifiedAuditVerb;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    session.call(
        "moot_file_memory",
        &args![
            "content" => "audit-nogrant-marker restricted content",
            "subject" => "audit-nogrant-marker restricted content",
            "location" => "vault/plans",
            "wing" => "audit-nogrant-wing",
            "sensitivity" => "restricted",
            "impatient" => true
        ],
    ).expect("file_memory must succeed");

    session.call(
        "moot_memory_search", &args!["query" => "audit-nogrant-marker", "wing" => "audit-nogrant-wing"],
    ).expect("dispatch must not throw");

    let coord = session.coord.lock().unwrap();
    let log = coord.audit_log(&session.default.handle).expect("audit log");
    assert!(
        log.ordered_entries().into_iter().all(|e| e.verb != UnifiedAuditVerb::SensitivityReadUnderGrant),
        "a restricted row read without a grant must not be recorded as read-under-grant"
    );
}

#[test]
fn normal_drawer_read_during_live_grant_does_not_emit_audit_entry() {
    use genius_locus_kit::audit::UnifiedAuditVerb;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let filed = session.call(
        "moot_file_memory",
        &args![
            "content" => "audit-normal-marker ordinary content",
            "subject" => "audit-normal-marker ordinary content",
            "location" => "vault/plans",
            "wing" => "audit-normal-wing",
            "impatient" => true
        ],
    ).expect("file_memory must succeed");
    let filed_id = filed["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("v2 file_memory must return memory_id")
        .to_owned();

    session.unlock("restricted");
    let result = session.call(
        "moot_memory_search", &args!["query" => "audit-normal-marker", "wing" => "audit-normal-wing"],
    ).expect("dispatch must not throw");
    assert_eq!(
        result["structuredContent"]["data"]["results"][0]["memory_id"].as_str().map(str::to_ascii_lowercase),
        Some(filed_id.to_ascii_lowercase()),
        "the normal drawer must be the first search hit; got: {result:?}"
    );

    let coord = session.coord.lock().unwrap();
    let log = coord.audit_log(&session.default.handle).expect("audit log");
    assert!(
        log.ordered_entries().into_iter().all(|e| e.verb != UnifiedAuditVerb::SensitivityReadUnderGrant),
        "a row admitted regardless of any grant must not be recorded as read-under-grant"
    );
}
