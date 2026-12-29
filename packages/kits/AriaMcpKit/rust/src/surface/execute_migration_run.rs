//! `execute_migration_run`: one migration run on the selected estate.

use super::*;

pub(super) fn execute_migration_run(request: crate::v2::orchestration::V2RunMigrationRequest, arguments: &serde_json::Value, registry: &crate::estate_registry::EstateRegistry, meta: &crate::v2::render::V2ResultMeta, now_millis: i64) -> Result<serde_json::Value, JSONRPCError> {
    let service = crate::v2::orchestration::V2OrchestrationService::new(registry.default.estate_id, crate::v2::orchestration_lower::SelectedOrchestrationLower::new(registry));
    // Effect write: the run retains candidate branches for a later
    // confirmation, and the mutation inventory lists it.
    render_orchestration("moot_migration_run", arguments, registry.default.estate_id, service.run_migration(request, now_millis), &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write))
}
