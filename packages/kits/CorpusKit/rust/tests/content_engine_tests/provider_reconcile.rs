// codechi:test rit
use super::*;

#[test]
fn provider_addition_and_subtraction_reconcile_without_residue() {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    let source: Arc<dyn CorpusContentSource> = Arc::new(StaticContentSource {
        records: vec![
            CorpusContentRecord {
                id: "drawer-a".into(),
                revision: 1,
                digest: content_digest("alpha provider coverage"),
                text: "alpha provider coverage".into(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
            CorpusContentRecord {
                id: "drawer-b".into(),
                revision: 1,
                digest: content_digest("beta provider coverage"),
                text: "beta provider coverage".into(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
        ],
    });
    let small = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source),
        vec![EmbeddingModelConfig::Deterministic],
    )
    .unwrap();
    small
        .index_content_structural_batch(&["drawer-a".into(), "drawer-b".into()], NOW)
        .unwrap();
    small.reconcile_configured_providers(NOW).unwrap();

    let big = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source),
        vec![
            EmbeddingModelConfig::Deterministic,
            EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
            },
        ],
    )
    .unwrap();
    big.reconcile_configured_providers(NOW).unwrap();
    big.reindex_with_budget(NOW, &corpus_kit::RetrainingBudget::unbounded()).unwrap();
    assert_eq!(big.covered_count("random-indexing-v1").unwrap(), Some(2));
    for table in ["corpus_provider_basis", "corpus_provider_basis_meta", "corpus_provider_counts"] {
        assert_eq!(
            storage
                .row_store()
                .count(
                    table,
                    Some(&StoragePredicate::Eq(
                        Column::new(table, "model_id"),
                        TypedValue::Text("random-indexing-v1".into()),
                    )),
                )
                .unwrap(),
            1,
        );
    }
    let maintained_anchor = big.maintained_vocab_anchor();
    assert!(maintained_anchor > 0);
    let reopened = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&source),
        vec![
            EmbeddingModelConfig::Deterministic,
            EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
            },
        ],
    )
    .unwrap();
    reopened.reconcile_configured_providers(NOW).unwrap();
    assert_eq!(reopened.maintained_vocab_anchor(), maintained_anchor);
    let before_retrain = reopened
        .provider_generations()
        .into_iter()
        .find(|(model_id, _)| model_id == "random-indexing-v1")
        .map(|(_, digest)| digest)
        .expect("persisted RI generation");
    let retrained = reopened
        .train_trainable_slots(NOW + 1, true)
        .expect("reopened engine must retain a trainable reconstruction witness");
    assert_eq!(
        retrained.get("random-indexing-v1"),
        Some(&before_retrain),
        "unchanged reopen + retrain must reproduce the persisted generation"
    );

    let removed = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        source,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .unwrap();
    removed.reconcile_configured_providers(NOW).unwrap();
    for table in [
        "vectors",
        "corpus_provider_basis",
        "corpus_provider_basis_meta",
        "corpus_provider_counts",
        "corpus_provider_coverage",
    ] {
        assert_eq!(
            storage
                .row_store()
                .count(
                    table,
                    Some(&StoragePredicate::Eq(
                        Column::new(table, "model_id"),
                        TypedValue::Text("random-indexing-v1".into()),
                    )),
                )
                .unwrap(),
            0,
            "retired provider residue survived in {table}",
        );
    }
    let claims = synapsekit::VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(claims
        .claims(corpus_kit::CLAIMS_CONSUMER)
        .unwrap()
        .iter()
        .all(|key| key.model_id != "random-indexing-v1"));
    removed.reconcile_configured_providers(NOW).unwrap();
    assert_eq!(
        removed.covered_count("corpus-deterministic-v1").unwrap(),
        Some(2),
    );
}
