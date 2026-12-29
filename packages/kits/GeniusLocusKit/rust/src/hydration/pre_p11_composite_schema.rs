use super::corpus_hops_after_v15::corpus_hops_after_v15;
use super::derivation_hops_after_v1::derivation_hops_after_v1;
use super::{composite_schema, pre_p14_composite_schema};
use persistence_kit::schema::SchemaDeclaration;

pub fn pre_p11_composite_schema() -> SchemaDeclaration {
    let mut schema = pre_p14_composite_schema();
    let canonical = locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration();
    schema.version = composite_schema().version - (locus_kit::schema::SCHEMA_VERSION - 20)
        - corpus_hops_after_v15() - derivation_hops_after_v1()
        - crate::preferred_worker::PreferredWorkerStore::schema_declaration().version - canonical.version;
    schema.tables.retain(|table| !canonical.tables.iter().any(|old| old.name == table.name));
    schema.indices.retain(|index| !canonical.indices.iter().any(|old| old.name == index.name));
    schema
}
