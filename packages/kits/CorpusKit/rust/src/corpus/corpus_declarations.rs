use super::*;
use persistence_kit::SchemaDeclaration;

pub(super) fn corpus_declarations() -> Vec<SchemaDeclaration> {
    vec![
        BundleStore::schema_declaration(),
        VectorStore::schema_declaration(),
        BasisStore::schema_declaration(),
        CorpusProviderCountsStore::schema_declaration(),
        RemovedSourceStore::schema_declaration(),
        CorpusErasureStore::schema_declaration(),
        CorpusSyncEngineStateStore::schema_declaration(),
        crate::schema_profile::inverted_index_declaration(),
    ]
}
