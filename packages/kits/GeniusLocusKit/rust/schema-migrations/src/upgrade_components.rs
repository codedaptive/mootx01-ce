use crate::MigrationChainError;
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use genius_locus_kit::hydration::{component_schemas, composite_schema};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};
use synapsekit::{VectorRepresentationClaims, VectorStore};

/// Brings every component declaration GeniusLocusKit defines to its current version on `storage`, then
/// moves a tableless composite row that is behind to its current version; an absent composite row stays
/// absent. The LocusKit, SynapseKit and CorpusKit declarations are left to those kits' own upgrades.
pub(crate) fn upgrade_components(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<(), MigrationChainError> {
    let mut other_kits = vec![
        locus_kit::schema::schema().kit_id,
        FactDerivationBindingStore::schema_declaration().kit_id,
        FactCanonicalValueStore::schema_declaration().kit_id,
        VectorStore::schema_declaration().kit_id,
        VectorRepresentationClaims::schema_declaration().kit_id,
        corpus_kit::attached_declaration().kit_id,
        WingLexiconStore::payload_schema_declaration().kit_id,
    ];
    other_kits.extend(corpus_kit::attached_component_declarations().into_iter().map(|component| component.kit_id));
    let composite = composite_schema();
    let stored = storage
        .current_schema_version_for(&composite.kit_id)
        .map_err(|error| MigrationChainError::Storage(format!("{} schema: {error}", composite.kit_id)))?;
    let composite_behind = stored > 0 && stored < composite.version;
    let owned = component_schemas()
        .into_iter()
        .filter(|component| !other_kits.contains(&component.kit_id));
    for schema in owned.chain(composite_behind.then_some(composite)) {
        migrate_schema(storage, &schema, admission).map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => MigrationChainError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => {
                MigrationChainError::Storage(format!("{} schema: {error}", schema.kit_id))
            }
        })?;
    }
    Ok(())
}
