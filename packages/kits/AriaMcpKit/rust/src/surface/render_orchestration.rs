use super::*;

/// Renders an orchestration result. A migration's success reply is its
/// `V2MigrationConfirmation`, fed the call's `arguments`, and names no estate;
/// the federated recall read names the selected estate. A lower failure is opaque: the caller gets a
/// fixed `orchestration_unavailable` refusal (or `estate_unavailable`) that says
/// nothing about why. The one exception is a confirmation refusal. It carries
/// CognitionKit's action text verbatim and is not retryable, because the same call
/// cannot succeed. That text names only the branch ids the caller itself supplied
/// and their status, so it reveals nothing the caller did not already name.
pub(super) fn render_orchestration<T: Serialize>(tool: &str, arguments: &serde_json::Value, estate_id: Uuid, result: Result<T, crate::v2::orchestration::V2OrchestrationFailure>, meta: &crate::v2::render::V2ResultMeta) -> Result<serde_json::Value, JSONRPCError> {
    match result {
        Ok(data) => {
            let data = serde_json::to_value(data).map_err(jsonrpc_internal)?;
            let migration = match tool {
                "moot_migration_run" => Some(crate::v2::write_confirmation::V2MigrationConfirmation::run(arguments, &data)),
                "moot_migration_confirm" => Some(crate::v2::write_confirmation::V2MigrationConfirmation::confirm(arguments, &data)),
                _ => None,
            };
            let (data, text) = match migration {
                Some(reply) => (reply.data, reply.text),
                None => (data, format!("{tool} completed for selected estate {estate_id}.")),
            };
            crate::v2::render::success(tool, &data, meta, &text).map_err(jsonrpc_internal)
        }
        Err(crate::v2::orchestration::V2OrchestrationFailure::ConfirmationRefused(action)) => Ok(crate::v2::render::refusal(tool, &crate::v2::render::V2OperationalRefusal { code: "orchestration_unavailable".to_owned(), message: action, retryable: false, recovery: None }, meta)),
        Err(error) => Ok(crate::v2::render::refusal(tool, &crate::v2::render::V2OperationalRefusal { code: if matches!(error, crate::v2::orchestration::V2OrchestrationFailure::EstateUnavailable) { "estate_unavailable" } else { "orchestration_unavailable" }.to_owned(), message: orchestration_unavailable_message::ORCHESTRATION_UNAVAILABLE_MESSAGE.to_owned(), retryable: true, recovery: None }, meta)),
    }
}
