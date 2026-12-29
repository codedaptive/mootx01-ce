use crate::SynapseKitDeclarationUpgrade;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SynapseKitSchemaUpgradeReport {
    pub vector_store: SynapseKitDeclarationUpgrade,
    pub claims: SynapseKitDeclarationUpgrade,
}
