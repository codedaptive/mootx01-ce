// sensitivity_inheritance_consolidation_tests.rs
//
// Rust twin of Swift `SensitivityInheritanceConsolidationTests` (§D.1, §D.3).
// Tests sensitivity inheritance at the GeniusLocusKit layer:
//
//   1. Mixed-sensitivity cluster → vague drawer carries max constituent tier.
//   2. Fold-in monotone ceiling: adding normal items to a restricted vague item
//      must not lower the tier (v2 must still carry restricted).
//   3. Secret vague item is invisible to vague_recall hop-1 (§D.3 ≤ elevated
//      ceiling added in §D.3).
//   4. Elevated vague item IS visible to vague_recall hop-1.
//   5. Privacy marks inherit (ruling V3 A): a vague drawer built from a
//      vault-class drawer (operational bit 30) carries bit 30 and the stricter
//      access (born private, max sensitivity), on the new-cluster path and on a
//      fold-in whose folded item is the vault drawer.
//
// Uses the same estate provisioning pattern as consolidation_cycle_tests/support.rs.

mod lineage_repair;
mod off_tier_read_up;
mod privacy_marks;
mod support;
mod tier_inheritance;
mod vague_recall_ceiling;
