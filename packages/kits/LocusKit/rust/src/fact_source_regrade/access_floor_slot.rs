use super::*;

/// The filed-access floor as a gate slot: kg_facts operational bits 17-36
/// ([`KGFact::ACCESS_FLOOR_MASK`]: the recorded flag 17, the floor's access
/// fields 18-35, the per-field mark 36), any value that fits the width.
/// Part of the kg_facts operational layout, declared here for the gated
/// demotion and re-grade writers; kg_facts has no noun vocabulary that every
/// kg_facts writer admits against:
/// `vocabulary::union_slots` is the drawer layout, whose feature_flags
/// (12-23), state_extension (24), lineage_clustering (25), vault_class (30)
/// and ever_accepted (31) slots overlap these bits, so it cannot hold this
/// slot, and a kg_facts row never passes through it on this path.
pub fn access_floor_slot() -> FieldSlot {
    FieldSlot::new(GateColumn::Operational, 17, 20, "access_floor")
}
