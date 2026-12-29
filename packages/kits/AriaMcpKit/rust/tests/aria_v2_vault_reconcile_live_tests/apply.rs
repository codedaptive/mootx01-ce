use std::{collections::HashSet, fs};

use aria_mcp::estate_registry::EstateRegistry;
use crate::test_support::SelectedV2Session;

use super::support::{
    data, drawer_contents, empty_certified_manifest, only, paths, reconcile, reconcile_data_schema,
    validate_json_schema, vault, write_note,
};

#[test]
fn reconcile_apply_reply_carries_candidates_and_import_report() {
    let (_scratch, vault) = vault();
    write_note(&vault, "Fresh.md", "fresh apply note");
    empty_certified_manifest(&vault);
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let schema = reconcile_data_schema(&session);
    let result = reconcile(&session, &vault, true);
    let data = data(&result);
    assert_eq!(data["added"], serde_json::json!(["Fresh.md"]));
    assert_eq!(data["modified"], serde_json::json!([]));
    assert_eq!(data["deleted"], serde_json::json!([]));
    assert_eq!(data["missing"], serde_json::json!([]));
    assert_eq!(data["candidate_count"], serde_json::json!(1));
    assert_eq!(data["import_set_count"], serde_json::json!(1));
    assert_eq!(data["candidates"], serde_json::json!([{
        "stable_source_key": "Fresh", "vault_path": "Fresh.md",
        "sha256": "d37ae96c648bda166562b424f7ada8a1dcd77887fca9cd2098c2fef090e672a6"
    }]));
    assert_eq!(data["import_report"], serde_json::json!({
        "drawers_written": 1, "drawers_updated": 0, "items_skipped": 0, "tunnels_created": 0,
        "fdc_classified": 0, "fdc_unclassified": 1,
        "drawers_skipped_unchanged": 0, "drawers_skipped_tombstoned": 0
    }));
    validate_json_schema(data, &schema, "data");
}

#[test]
fn reconcile_apply_never_expunges_after_an_exported_file_is_deleted() {
    let (_scratch, vault) = vault();
    write_note(&vault, "Deleted.md", "this file disappears but estate state survives");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    empty_certified_manifest(&vault);
    let imported = reconcile(&session, &vault, true);
    assert_eq!(paths(&imported, "added"), only("Deleted.md"));
    assert!(drawer_contents(&session).iter().any(|content|
        content.contains("this file disappears but estate state survives")),
        "the initial selected-v2 import must create the real drawer that deletion must not expunge");

    fs::remove_file(vault.join("Deleted.md")).unwrap();
    let result = reconcile(&session, &vault, true);
    assert_eq!(paths(&result, "deleted"), only("Deleted.md"));
    assert!(drawer_contents(&session).iter().any(|content|
        content.contains("this file disappears but estate state survives")),
        "a deleted exported path must never expunge its already-imported drawer");
}

#[test]
fn reconcile_apply_ingests_a_fresh_foreign_note() {
    let (_scratch, vault) = vault();
    empty_certified_manifest(&vault);
    write_note(&vault, "Foreign.md", "foreign vault note must be ingested");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let applied = reconcile(&session, &vault, true);
    assert!(paths(&applied, "added").contains("Foreign.md"));
    assert!(drawer_contents(&session).iter().any(|content| content.contains("foreign vault note")));
}

#[test]
fn reconcile_apply_imports_the_modified_note_only() {
    let (_scratch, vault) = vault();
    write_note(&vault, "Changed.md", "original changed note");
    write_note(&vault, "Unchanged.md", "unchanged control note");
    empty_certified_manifest(&vault);
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let seeded = reconcile(&session, &vault, true);
    assert_eq!(paths(&seeded, "added"), HashSet::from([
        "Changed.md".to_owned(), "Unchanged.md".to_owned(),
    ]));
    assert!(drawer_contents(&session).iter().any(|content| content.contains("unchanged control note")));

    fs::write(vault.join("Changed.md"), "# Changed\n\nmodified-only payload\n").unwrap();
    let dry = reconcile(&session, &vault, false);
    assert_eq!(paths(&dry, "modified"), only("Changed.md"));
    assert_eq!(paths(&dry, "added"), HashSet::new());
    assert_eq!(paths(&dry, "deleted"), HashSet::new());
    assert_eq!(data(&dry)["candidate_count"], serde_json::json!(1));
    assert_eq!(data(&dry)["import_set_count"], serde_json::json!(1));
    let applied = reconcile(&session, &vault, true);
    assert_eq!(paths(&applied, "modified"), only("Changed.md"));
    assert_eq!(data(&applied)["candidate_count"], serde_json::json!(1));
    assert_eq!(data(&applied)["import_set_count"], serde_json::json!(1));
    assert!(drawer_contents(&session).iter().any(|content| content.contains("modified-only payload")));
    assert_eq!(drawer_contents(&session).iter().filter(|content|
        content.contains("unchanged control note")).count(), 1,
        "the unchanged imported drawer must remain exactly once and unchanged");
}
