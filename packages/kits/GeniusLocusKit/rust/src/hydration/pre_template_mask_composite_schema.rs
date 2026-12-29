// hydration/pre_template_mask_composite_schema.rs — the frozen 1.14 composite.

use persistence_kit::schema::SchemaDeclaration;
use super::pre_quality_rank_composite_schema;
/// Frozen 1.14 composite: LocusKit v21, before the v22 template mask
/// (ADR-037). The frozen 1.15 composite without `kg_facts.template_bitmap`, one
/// version lower: the LocusKit v21 contribution, held there through the 1.15
/// composite's fixed LocusKit v22 one.
pub fn pre_template_mask_composite_schema() -> SchemaDeclaration {
    let mut schema = pre_quality_rank_composite_schema();
    schema.version -= 1;
    for table in &mut schema.tables {
        if table.name == "kg_facts" { table.columns.retain(|column| column.name != "template_bitmap"); }
    }
    schema
}
