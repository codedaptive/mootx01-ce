use crate::v2::render::V2ResultMeta;

pub(super) fn meta_for(base: &V2ResultMeta, effect: crate::v2::operation::V2OperationEffect) -> V2ResultMeta { V2ResultMeta { build_id: base.build_id.clone(), capability_digest: base.capability_digest.clone(), effect, completeness: base.completeness.clone() } }
