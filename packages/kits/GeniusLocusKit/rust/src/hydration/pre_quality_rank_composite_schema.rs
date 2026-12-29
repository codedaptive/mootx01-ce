use super::corpus_hops_after_v15::corpus_hops_after_v15;
use super::derivation_hops_after_v1::derivation_hops_after_v1;
use super::replication_schema;
use persistence_kit::schema::SchemaDeclaration;

pub fn pre_quality_rank_composite_schema() -> SchemaDeclaration {
    let mut schema = replication_schema();
    schema.version -= (locus_kit::schema::SCHEMA_VERSION - 22)
        + corpus_hops_after_v15() + derivation_hops_after_v1();
    schema.tables.retain(|table| table.name != "corpus_provider_basis_meta");
    for table in &mut schema.tables {
        if table.name == "derivation_results" { table.columns.retain(|column| column.name != "quality_rank"); }
    }
    schema
}
