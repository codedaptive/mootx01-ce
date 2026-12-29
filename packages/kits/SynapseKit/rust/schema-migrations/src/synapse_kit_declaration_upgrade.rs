#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SynapseKitDeclarationUpgrade {
    pub kit_id: String,
    pub stored_version: i32,
    pub reached_version: i32,
}
