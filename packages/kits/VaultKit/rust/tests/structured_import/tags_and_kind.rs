// codechi:test rit
//! Structured import: tags and kind land as KG facts and round-trip through
//! export. Over 150 lines: the tag and kind tests are one behaviour
//! (record metadata as KG facts) and are kept together in one file.

use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID;
use vault_kit::{DrawerMapping, NoteIR};

use super::support::{import_structured, open_one, NOW};

// ---------------------------------------------------------------------------
// Tags import → queryable KG facts + round-trip export
// ---------------------------------------------------------------------------

/// Tags land as KG facts with "tagged" predicate.
#[test]
fn tags_import_as_kg_facts() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let note = NoteIR::new(
        "notes/tagged-note",
        vec![vault_kit::Block::markdown("A tagged note.")],
        Default::default(),
        vec![],
        vec!["swift".to_string(), "testing".to_string(), "vaultkit".to_string()],
        "",
        None,
        None,
    );

    import_structured(&mapping, &note, &mut coord, &handle);

    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    let tag_facts: Vec<_> = kg_facts
        .iter()
        .filter(|f| f.subject.starts_with("tag:") && f.predicate == "tagged")
        .collect();
    assert_eq!(
        tag_facts.len(),
        3,
        "three tags must produce three KG facts; got {}",
        tag_facts.len()
    );
    let tag_values: std::collections::HashSet<&str> = tag_facts
        .iter()
        .map(|f| f.subject.strip_prefix("tag:").unwrap_or(""))
        .collect();
    assert!(tag_values.contains("swift"), "tag 'swift' must be a KG fact");
    assert!(tag_values.contains("testing"), "tag 'testing' must be a KG fact");
    assert!(tag_values.contains("vaultkit"), "tag 'vaultkit' must be a KG fact");
}

/// Tags round-trip: import→export reconstructs tags from KG facts.
#[test]
fn tags_round_trip_import_export() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let note = NoteIR::new(
        "notes/tagged-note",
        vec![vault_kit::Block::markdown("A tagged note.")],
        Default::default(),
        vec![],
        vec!["alpha".to_string(), "beta".to_string()],
        "",
        None,
        None,
    );
    import_structured(&mapping, &note, &mut coord, &handle);

    let projection = mapping
        .export(&coord, &handle, NOW, vault_kit::VaultExportScope::Believed)
        .expect("export must succeed");
    assert_eq!(projection.notes.len(), 1, "export must produce one note");
    let exported_tags: std::collections::HashSet<&str> =
        projection.notes[0].tags.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        exported_tags,
        ["alpha", "beta"].iter().copied().collect::<std::collections::HashSet<_>>(),
        "export must reconstruct tags from KG facts (hard-close #29-A round-trip)"
    );
}

// ---------------------------------------------------------------------------
// kind != "note" → typed KG fact + round-trip
// ---------------------------------------------------------------------------

/// kind "fact" lands as a KG fact with subject "record:kind".
#[test]
fn kind_fact_lands_as_kg_fact() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let mut note = NoteIR::new(
        "notes/fact-record",
        vec![vault_kit::Block::markdown("Alice works at Acme.")],
        Default::default(),
        vec![],
        vec![],
        "",
        None,
        None,
    );
    note.kind = "fact".to_string();
    import_structured(&mapping, &note, &mut coord, &handle);

    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    let kind_fact = kg_facts
        .iter()
        .find(|f| f.subject == "record:kind" && f.predicate == "is");
    assert!(kind_fact.is_some(), "kind 'fact' must produce a 'record:kind' KG fact");
    assert_eq!(kind_fact.unwrap().object, "fact", "KG fact object must be 'fact'");
}

/// kind "journal" round-trips import→export.
#[test]
fn kind_journal_round_trips() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let mut note = NoteIR::new(
        "notes/journal-entry",
        vec![vault_kit::Block::markdown("Today I shipped the adapter.")],
        Default::default(),
        vec![],
        vec![],
        "",
        None,
        None,
    );
    note.kind = "journal".to_string();
    import_structured(&mapping, &note, &mut coord, &handle);

    let projection = mapping
        .export(&coord, &handle, NOW, vault_kit::VaultExportScope::Believed)
        .expect("export must succeed");
    assert_eq!(projection.notes.len(), 1, "export must produce one note");
    assert_eq!(
        projection.notes[0].kind, "journal",
        "export must reconstruct kind from KG fact (hard-close #29-B round-trip)"
    );
}

/// kind "note" (default) produces NO "record:kind" KG fact.
#[test]
fn kind_note_produces_no_kg_fact() {
    let (mut coord, handle) = open_one();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    let note = NoteIR::new(
        "notes/plain-note",
        vec![vault_kit::Block::markdown("A plain note.")],
        Default::default(),
        vec![],
        vec![],
        "",
        None,
        None,
    );
    // kind defaults to "note" — no kind KG fact must be filed.
    import_structured(&mapping, &note, &mut coord, &handle);

    let kg_facts = coord.recall_kg_facts(&handle).expect("recall_kg_facts");
    let kind_fact = kg_facts.iter().find(|f| f.subject == "record:kind");
    assert!(
        kind_fact.is_none(),
        "default kind 'note' must not produce a 'record:kind' KG fact (export default)"
    );
}
