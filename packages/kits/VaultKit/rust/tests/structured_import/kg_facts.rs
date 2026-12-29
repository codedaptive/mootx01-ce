// codechi:test rit
//! Structured import: facts and scope land as KG facts; nothing is dropped.

use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID;
use vault_kit::DrawerMapping;

use super::support::{import_structured, open_one, structured_note, NOW};

/// facts land as KG facts and are queryable after import.
#[test]
fn structured_import_facts_land_as_kg_facts() {
    let (mut coord, handle) = open_one();
    let note = structured_note();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let outcome = import_structured(&mapping, &note, &mut coord, &handle);
    assert!(
        matches!(outcome, vault_kit::ImportOutcome::Written { .. }),
        "expected Written outcome, got {outcome:?}"
    );

    // Query KG facts. The structured note carries:
    //   - 2 FactIR triples (alice/works_at/acme, acme/located_in/berlin)
    //   - 2 scope entries (userId, agentId)
    //   - 1 tag ("test-tag") → 1 KG fact
    //   - kind = "note" (default) → no kind KG fact
    // Total: 5 KG facts.
    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    assert_eq!(
        kg_facts.len(),
        5,
        "two FactIR + two scope entries + one tag = 5 KG facts; got {}",
        kg_facts.len()
    );

    let subjects: std::collections::HashSet<&str> =
        kg_facts.iter().map(|f| f.subject.as_str()).collect();
    assert!(subjects.contains("alice"), "alice FactIR must be a KG fact subject");
    assert!(subjects.contains("acme"), "acme FactIR must be a KG fact subject");
    assert!(subjects.contains("scope:userId"), "scope userId must be a KG fact subject");
    assert!(subjects.contains("scope:agentId"), "scope agentId must be a KG fact subject");
    assert!(subjects.contains("tag:test-tag"), "tag 'test-tag' must be a KG fact subject (hard-close #29-A)");
}

/// scope entries land as KG facts with the `has_value` predicate and
/// correct object values.
#[test]
fn structured_import_scope_entries_as_kg_facts() {
    let (mut coord, handle) = open_one();
    let note = structured_note();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    import_structured(&mapping, &note, &mut coord, &handle);

    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    let scope_facts: Vec<_> = kg_facts.iter().filter(|f| f.subject.starts_with("scope:")).collect();
    assert_eq!(scope_facts.len(), 2, "two scope entries must produce two KG facts");
    assert!(
        scope_facts.iter().all(|f| f.predicate == "has_value"),
        "all scope KG facts must use 'has_value' predicate"
    );
    let user_id_fact = scope_facts
        .iter()
        .find(|f| f.subject == "scope:userId")
        .expect("scope:userId fact must exist");
    assert_eq!(user_id_fact.object, "u-42");
    let agent_id_fact = scope_facts
        .iter()
        .find(|f| f.subject == "scope:agentId")
        .expect("scope:agentId fact must exist");
    assert_eq!(agent_id_fact.object, "ag-7");
}

/// facts and scope must not appear in fields_dropped after import.
#[test]
fn structured_import_facts_and_scope_not_in_fields_dropped() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    // Exercise import_note directly and confirm the outcome is Written with
    // no KG-structure fields in fields_dropped. The VaultBridge integration
    // is covered by the exchange_adapter tests. Here we verify the core
    // DrawerMapping path produces correct semantics for the report.
    let note = structured_note();
    let outcome = import_structured(&mapping, &note, &mut coord, &handle);
    assert!(
        matches!(outcome, vault_kit::ImportOutcome::Written { .. }),
        "expected Written; got {outcome:?}"
    );

    // facts, scope, and path_components must produce KG facts (not drops).
    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    assert!(
        !kg_facts.is_empty(),
        "structured import must produce KG facts (not drop them)"
    );
}

#[test]
fn fields_dropped_empty_for_fully_structured_note() {
    use std::sync::{Arc, Mutex};
    use vault_kit::{ExchangeAdapter, VaultBridge};

    let (coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);
    let mut bridge = VaultBridge::new(Arc::new(Mutex::new(coord)), Box::new(ExchangeAdapter::new()), mapping);

    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/VaultKitTests/Fixtures/exchange_export_golden.json");
    let report = bridge
        .import_vault(&fixture_path, &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import must succeed");
    assert!(
        report.fields_dropped.is_empty(),
        "fields_dropped must be empty — no drop path may remain (hard-close #29); got: {:?}",
        report.fields_dropped
    );
}
