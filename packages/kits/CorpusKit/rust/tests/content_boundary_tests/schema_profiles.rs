// codechi:test zit
use super::*;

// ── Schema profiles ──────────────────────────────────────────────────────

#[test]
fn attached_profile_contains_no_canonical_content_table() {
    let profile = corpus_kit::attached_declaration();
    assert_eq!(profile.version, 17);
    assert!(profile.tables.is_empty() && profile.indices.is_empty() && profile.migrations.is_empty());
    let components = attached_component_declarations();
    let names: std::collections::BTreeSet<&str> =
        components.iter().flat_map(|d| &d.tables).map(|t| t.name.as_str()).collect();
    for excluded in attached_excluded_tables() {
        assert!(
            !names.contains(excluded),
            "attached profile leaks {excluded}"
        );
    }
    // corpus_bitmap_generation is the global basis-generation singleton.
    let expected: std::collections::BTreeSet<&str> = [
        "corpus_index_state",
        "corpus_bitmap_generation",
        "corpus_provider_coverage",
        "iix_termfreqs",
        "iix_doclens",
        "corpus_provider_basis",
        "corpus_provider_basis_meta",
        "corpus_provider_configuration",
        "corpus_provider_counts",
        "corpus_provider_count_references",
        // Provider vocabulary is term-keyed, not one blob whose size scales with
        // vocabulary. Its `term TEXT` column is derived vocabulary, not canonical
        // content: iix_termfreqs already keys postings by (term, item_id), which
        // is strictly more revealing. The guard this profile enforces is the
        // "no column named text" assertion below: no place a verbatim copy of
        // canonical content could land, which a per-term vector column does not offer.
        "corpus_provider_vocab",
        // The counts pair is integer-keyed (CORPUS-COUNTS-01): the dictionary `term TEXT`
        // holds tokens, and the payload carries only integer keys and vector bytes.
        "corpus_provider_term_dictionary",
        "corpus_provider_term_payload",
    ]
    .into_iter()
    .collect();
    assert_eq!(names, expected);
    for table in components.iter().flat_map(|d| &d.tables) {
        assert!(
            !table.columns.iter().any(|c| c.name == "text"),
            "attached table {} must not carry a text column",
            table.name
        );
    }
}

#[test]
fn standalone_profile_gates_passages_on_configuration() {
    let profile = corpus_kit::standalone_declaration();
    assert_eq!(profile.version, if cfg!(feature = "standalone-passages") { 21 } else { 20 });
    assert!(profile.tables.is_empty() && profile.indices.is_empty() && profile.migrations.is_empty());
    let components = standalone_component_declarations();
    let without: std::collections::BTreeSet<String> = components.iter()
        .flat_map(|d| &d.tables).map(|t| t.name.clone()).collect();
    assert!(without.contains("corpus_documents"));
    assert!(without.contains("corpus_index_state"));
    assert!(!without.contains("corpus_passages"));
    assert!(!without.contains("chunks"));
    assert!(!without.contains("corpus_metadata"));

    #[cfg(feature = "standalone-passages")]
    {
        assert!(without.contains("corpus_index_configuration"));
        let declaration = corpus_kit::CorpusPassagesStore::schema_declaration();
        let passages = declaration.tables.iter().find(|table| table.name == "corpus_passages").unwrap();
        assert!(!passages.columns.iter().any(|c| c.name == "text"));
        assert!(passages
            .columns
            .iter()
            .any(|c| c.name == "policy_fingerprint"));
    }
    #[cfg(not(feature = "standalone-passages"))]
    assert!(!without.contains("corpus_index_configuration"));
}

#[test]
fn attached_profile_opens_without_canonical_content_tables() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_attached_profile(storage.as_ref());
    let row_store = storage.row_store();
    assert_eq!(row_store.count("corpus_index_state", None).unwrap(), 0);
    assert_eq!(row_store.count("iix_termfreqs", None).unwrap(), 0);
    assert_eq!(row_store.count("corpus_provider_basis", None).unwrap(), 0);
    // Absence from the catalog: a row read on an undeclared table fails whether
    // or not the table exists, so it cannot prove absence.
    assert!(!storage.table_exists("corpus_documents").expect("table_exists corpus_documents"));
    assert!(!storage.table_exists("chunks").expect("table_exists chunks"));
}
