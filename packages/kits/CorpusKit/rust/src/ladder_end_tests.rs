// codechi:test rit
#[test]
fn every_ladder_ends_at_its_declared_version() {
    let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
        ("BasisStore", crate::basis_store::BasisStore::schema_declaration()),
        ("BundleStore", crate::bundle_store::BundleStore::schema_declaration()),
        ("CorpusProviderCountsStore", crate::corpus_provider_counts_store::CorpusProviderCountsStore::schema_declaration()),
        ("CorpusDocumentStore", crate::document_store::CorpusDocumentStore::schema_declaration()),
        ("CorpusErasureStore", crate::erasure_store::CorpusErasureStore::schema_declaration()),
        ("CorpusIndexStateStore", crate::index_state_store::CorpusIndexStateStore::schema_declaration()),
        ("CorpusIngestAccountingSchema", crate::engine::ingest_accounting_schema::schema_declaration()),
        ("CorpusProviderConfigurationStore", crate::provider_configuration_store::CorpusProviderConfigurationStore::schema_declaration()),
        ("CorpusProviderCoverageStore", crate::provider_coverage_store::CorpusProviderCoverageStore::schema_declaration()),
        ("CorpusSyncEngineStateStore", crate::sync_engine_state_store::CorpusSyncEngineStateStore::schema_declaration()),
        ("RemovedSourceStore", crate::removed_source_store::RemovedSourceStore::schema_declaration()),
        ("inverted index", crate::schema_profile::inverted_index_declaration()),
    ];
    // The index configuration store exists only with standalone passage indexing.
    #[cfg(feature = "standalone-passages")]
    let declarations = {
        let mut all = declarations;
        all.push((
            "CorpusIndexConfigurationStore",
            crate::index_configuration_store::CorpusIndexConfigurationStore::schema_declaration(),
        ));
        all
    };
    for (name, declaration) in declarations {
        let end = declaration.migrations.iter().map(|m| m.to_version).max();
        assert!(
            declaration.ladder_ends_at_declared_version(),
            "{name}: declared {}, ladder ends at {end:?}",
            declaration.version
        );
    }
}
