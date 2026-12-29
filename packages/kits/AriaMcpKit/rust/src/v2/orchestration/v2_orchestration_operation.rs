//! The four typed orchestration operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2OrchestrationOperation {
    Synthesize,
    RunMigration,
    ConfirmMigration,
    FederatedSearch,
}
