//! `execute_migration_confirm`: one migration confirmation on the selected estate.

use super::*;

pub(super) fn execute_migration_confirm(request: crate::v2::orchestration::V2ConfirmMigrationRequest, arguments: &serde_json::Value, registry: &crate::estate_registry::EstateRegistry, meta: &crate::v2::render::V2ResultMeta, now_millis: i64) -> Result<serde_json::Value, JSONRPCError> {
    let service = crate::v2::orchestration::V2OrchestrationService::new(registry.default.estate_id, crate::v2::orchestration_lower::SelectedOrchestrationLower::new(registry));
    render_orchestration("moot_migration_confirm", arguments, registry.default.estate_id, service.confirm_migration(request, now_millis), &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write))
}
