/// What `upgrade_convergence_kit_schema` did to one side declaration: its ledger
/// version before the routine ran and after. Both are 0 when the store holds no
/// ledger row for `kit_id`, and they are equal when no hop ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvergenceKitSchemaUpgrade {
    pub kit_id: String,
    pub stored_version: i32,
    pub reached_version: i32,
}
