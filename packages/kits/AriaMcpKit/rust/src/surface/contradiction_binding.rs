//! `contradiction_binding`: the contradiction analysis binding of the selected estate and caller.

use super::*;

pub(super) fn contradiction_binding(
    registry: &crate::estate_registry::EstateRegistry,
) -> crate::v2::contradictions::V2ContradictionAnalysisBinding {
    let estate_id = selected_memory_list_estate_id(registry);
    crate::v2::contradictions::V2ContradictionAnalysisBinding {
        estate_id,
        authorization_context: format!("selected-v2-public:{}", registry.server_identity),
        // The lower serializable proposal boundary recomputes the selected
        // source/evidence digests, so a changed row cannot become a proposal
        // merely because the public caller binding is unchanged.
        analysis_revision: format!("selected-v2-contradictions:{}:{}", estate_id.hyphenated(), registry.server_identity),
    }
}
