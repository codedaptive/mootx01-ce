use persistence_kit::schema::SchemaDeclaration;
use super::{composite_schema, pre_p03_composite_schema, pre_p06_composite_schema,
    pre_p11_composite_schema, pre_p14_composite_schema, pre_quality_rank_composite_schema,
    pre_template_mask_composite_schema};

/// The historical composite a store at ledger version `stored` holds, or `None` from the current version on.
pub(crate) fn frozen_composite_schema(stored: i32) -> Option<SchemaDeclaration> {
    let pre_template_mask = pre_template_mask_composite_schema();
    let pre_quality_rank = pre_quality_rank_composite_schema();
    if stored < pre_p06_composite_schema().version { return Some(pre_p03_composite_schema()); }
    if stored < pre_p11_composite_schema().version { return Some(pre_p06_composite_schema()); }
    if stored < pre_p14_composite_schema().version { return Some(pre_p11_composite_schema()); }
    if stored < pre_template_mask.version { return Some(pre_p14_composite_schema()); }
    if stored < pre_quality_rank.version { return Some(pre_template_mask); }
    if stored < composite_schema().version { return Some(pre_quality_rank); }
    None
}
