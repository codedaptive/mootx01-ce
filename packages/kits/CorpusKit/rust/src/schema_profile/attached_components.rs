// attached_components.rs: `attached_component_declarations`, the attached profile's components.

use super::inverted_index_declaration;
use crate::basis_store::BasisStore;
use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::index_state_store::CorpusIndexStateStore;
use crate::provider_configuration_store::CorpusProviderConfigurationStore;
use crate::provider_coverage_store::CorpusProviderCoverageStore;
use persistence_kit::SchemaDeclaration;

/// The attached profile's component declarations, in the order an open takes them. Each
/// component owns its tables and records them under its own kit ID. Every table is
/// rebuildable derived state keyed by the canonical content ID.
pub fn attached_component_declarations() -> Vec<SchemaDeclaration> {
    vec![
        CorpusIndexStateStore::schema_declaration(),
        CorpusProviderCoverageStore::schema_declaration(),
        CorpusProviderConfigurationStore::schema_declaration(),
        inverted_index_declaration(),
        BasisStore::schema_declaration(),
        CorpusProviderCountsStore::schema_declaration(),
    ]
}
