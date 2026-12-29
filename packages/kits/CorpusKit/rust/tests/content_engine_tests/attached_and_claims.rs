// codechi:test rit
use super::*;

#[test]
fn attached_engine_opens_without_content_tables_and_returns_drawer_ids() {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    let text_a = "Attached drawer content about llamas.";
    let text_b = "Another drawer about compilers.";
    let source = Arc::new(StaticContentSource {
        records: vec![
            CorpusContentRecord {
                id: "drawer-a".into(),
                revision: 1,
                digest: content_digest(text_a),
                text: text_a.into(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
            CorpusContentRecord {
                id: "drawer-b".into(),
                revision: 1,
                digest: content_digest(text_b),
                text: text_b.into(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
        ],
    });
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        source,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .unwrap();
    engine.index_content("drawer-a", NOW).unwrap();
    engine.index_content("drawer-b", NOW).unwrap();

    for table in [
        "corpus_documents",
        "chunks",
        "corpus_metadata",
        "corpus_passages",
    ] {
        // Absence from the catalog, not a failed row read (an undeclared table
        // refuses the read whether or not it exists).
        assert!(
            !storage.table_exists(table).expect("table_exists"),
            "attached estate must not contain {table}"
        );
    }
    let hits = engine.recall("llamas", 10).unwrap();
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("drawer-a"));
}

#[test]
fn engine_claims_its_representations() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    store.put("Claimed content.", "drawer-c", NOW).unwrap();
    engine.index_content("drawer-c", NOW).unwrap();

    let claims = synapsekit::VectorRepresentationClaims::new(storage);
    let claimed = claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap();
    assert!(claimed.contains(&synapsekit::VectorRepresentationKey::new(
        "corpus-deterministic-v1",
        "1.0.0",
        0
    )));
    // The whole-record float lane (vector_index 1) is claimed for every slot;
    // lane 0 only in standalone mode or for the default slot (register_claims).
    let float_lane = synapsekit::VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1);
    assert_eq!(
        claimed.contains(&float_lane),
        true,
        "lane 1 is always claimed (float lane is always on)"
    );
}
