//! The tool name of each `V2OrchestrationOperation`.
use super::{V2OrchestrationOperation, CONFIRM_MIGRATION_TOOL, FEDERATED_SEARCH_TOOL, RUN_MIGRATION_TOOL, SYNTHESIZE_TOOL};

impl V2OrchestrationOperation {
    pub const fn tool_name(self) -> &'static str {
        match self {
            Self::Synthesize => SYNTHESIZE_TOOL,
            Self::RunMigration => RUN_MIGRATION_TOOL,
            Self::ConfirmMigration => CONFIRM_MIGRATION_TOOL,
            Self::FederatedSearch => FEDERATED_SEARCH_TOOL,
        }
    }
}
