use crate::grants::GrantStore;
use persistence_kit::schema::SchemaDeclaration;

/// The schema declaration of each component of the estate layout, under its own kit ID.
pub fn component_schemas() -> Vec<SchemaDeclaration> {
    let mut schemas = vec![
        locus_kit::schema::schema(),
        synapsekit::VectorStore::schema_declaration(),
        synapsekit::VectorRepresentationClaims::schema_declaration(),
    ];
    schemas.extend(corpus_kit::attached_component_declarations());
    schemas.extend([
        corpus_kit::attached_declaration(),
        crate::estate_format::EstateFormatStore::schema_declaration(),
        GrantStore::schema_declaration(),
        crate::matrix::MatrixRecordStore::schema_declaration(),
        crate::derivations::DerivationStore::schema_declaration(),
        locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration(),
        corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration(),
        locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration(),
        crate::preferred_worker::PreferredWorkerStore::schema_declaration(),
    ]);
    schemas
}
