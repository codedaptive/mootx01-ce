// hydration/derivation_hops_after_v1.rs — the derivation version addends every composite frozen
// before format 1.16 subtracts.
/// GeniusLocusKitDerivations hops after v1: v2 adds
/// `derivation_results.quality_rank`. Every composite frozen before format
/// 1.16 subtracts them.
pub(super) fn derivation_hops_after_v1() -> i32 {
    crate::derivations::DerivationStore::schema_declaration().version - 1
}
