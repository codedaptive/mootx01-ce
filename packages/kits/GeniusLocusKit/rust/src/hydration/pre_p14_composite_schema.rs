// hydration/pre_p14_composite_schema.rs — the frozen 1.13 composite.

use persistence_kit::schema::SchemaDeclaration;
use super::pre_template_mask_composite_schema;
/// Frozen 1.13 composite: excludes the `kg_facts.derivation_result_id` column
/// and the preferred-worker tables from the frozen 1.14 composite. Its version
/// carries the LocusKit v20 contribution, held there through the 1.15
/// composite's fixed LocusKit v22 one.
pub fn pre_p14_composite_schema() -> SchemaDeclaration {
    let mut schema = pre_template_mask_composite_schema();
    let workers = crate::preferred_worker::PreferredWorkerStore::schema_declaration();
    schema.version -= 1 + workers.version;
    schema.tables.retain(|table| !workers.tables.iter().any(|old| old.name == table.name));
    schema.indices.retain(|index| !workers.indices.iter().any(|old| old.name == index.name));
    for table in &mut schema.tables {
        if table.name == "kg_facts" { table.columns.retain(|column| column.name != "derivation_result_id"); }
    }
    schema
}
