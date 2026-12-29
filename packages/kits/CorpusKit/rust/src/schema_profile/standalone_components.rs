// standalone_components.rs: `standalone_component_declarations`, the standalone profile's components.

use super::attached_component_declarations;
use crate::document_store::CorpusDocumentStore;
use crate::sync_engine_state_store::CorpusSyncEngineStateStore;
use persistence_kit::SchemaDeclaration;

/// The standalone profile's component declarations, in the order an open takes them: the sync
/// engine state and the canonical documents, then the derived state an attached store also
/// holds. A `standalone-passages` build adds the index configuration, whatever index unit the
/// caller asks for, so the profile version depends only on the build.
pub fn standalone_component_declarations() -> Vec<SchemaDeclaration> {
    let mut components = vec![
        CorpusSyncEngineStateStore::schema_declaration(),
        CorpusDocumentStore::schema_declaration(),
    ];
    components.extend(attached_component_declarations());
    #[cfg(feature = "standalone-passages")]
    components.push(
        crate::index_configuration_store::CorpusIndexConfigurationStore::schema_declaration(),
    );
    components
}
