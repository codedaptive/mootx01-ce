use super::*;
use crate::schema_profile::{attached_component_declarations, standalone_component_declarations};
use persistence_kit::SchemaDeclaration;

/// The declarations an engine open takes, in order: the profile's components, the passage ranges
/// when a standalone engine indexes token windows, the profile, then the vector store and its
/// representation claims.
pub(super) fn engine_declarations(configuration: &CorpusContentConfiguration) -> Vec<SchemaDeclaration> {
    let mut declarations = match configuration.mode() {
        CorpusOperatingMode::Standalone => {
            let mut declarations = standalone_component_declarations();
            #[cfg(feature = "standalone-passages")]
            if matches!(configuration.index_unit(), CorpusIndexUnitPolicy::TokenWindows { .. }) {
                declarations.push(crate::passages_store::CorpusPassagesStore::schema_declaration());
            }
            declarations.push(standalone_declaration());
            declarations
        }
        CorpusOperatingMode::Attached => {
            let mut declarations = attached_component_declarations();
            declarations.push(attached_declaration());
            declarations
        }
    };
    declarations.extend([VectorStore::schema_declaration(), VectorRepresentationClaims::schema_declaration()]);
    declarations
}
