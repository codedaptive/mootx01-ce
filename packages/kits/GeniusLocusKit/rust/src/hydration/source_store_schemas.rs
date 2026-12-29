// hydration/source_store_schemas.rs — the per-kit declarations every source store records
// under its own kit ID.

use persistence_kit::schema::SchemaDeclaration;
/// The per-kit declarations every source store records under its own kit ID:
/// `provision` opens each one on a new estate, LocusOnly included. The
/// preferred worker, derivation, fact binding, wing-lexicon payload and
/// canonical value tables also belong to the composite, which a LocusOnly or
/// CorpusOnly estate never opens; the estate preferences table belongs to no
/// composite. Swift twin:
/// `GeniusLocusKitSchema.sourceStoreDeclarations`.
pub fn source_store_schemas() -> Vec<SchemaDeclaration> {
    vec![
        crate::preferred_worker::PreferredWorkerStore::schema_declaration(),
        crate::derivations::DerivationStore::schema_declaration(),
        locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration(),
        corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration(),
        locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration(),
        crate::estate_preference_table::EstatePreferenceTable::schema_declaration(),
    ]
}
