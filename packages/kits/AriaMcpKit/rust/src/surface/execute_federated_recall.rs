//! `execute_federated_recall`: one federated recall on the selected estate.

use super::*;

pub(super) fn execute_federated_recall(request: crate::v2::orchestration::V2FederatedSearchRequest, arguments: &serde_json::Value, registry: &crate::estate_registry::EstateRegistry, meta: &crate::v2::render::V2ResultMeta, now_millis: i64) -> Result<serde_json::Value, JSONRPCError> {
    let service = crate::v2::orchestration::V2OrchestrationService::new(registry.default.estate_id, crate::v2::orchestration_lower::SelectedOrchestrationLower::new(registry));
    render_orchestration("moot_federated_recall", arguments, registry.default.estate_id, service.federated_search(request, now_millis), meta)
}
