//! `execute_estate_diagnostics`: one estate diagnostics request, run and rendered.

use super::*;

pub(crate) fn execute_estate_diagnostics(
    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation,
    request: crate::v2::estate_diagnostics::EstateDiagnosticsRequest,
    registry: &crate::estate_registry::EstateRegistry,
    build_id: &str,
    now_millis: i64,
    version_skew: &str,
    update_advisory: Option<&crate::dispatcher::UpdateAdvisoryProvider>,
    meta: &crate::v2::render::V2ResultMeta,
) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::estate_diagnostics::EstateDiagnosticsOperation;
    let tool = match operation {
        EstateDiagnosticsOperation::Status => crate::v2::estate_diagnostics::ESTATE_STATUS_TOOL,
        EstateDiagnosticsOperation::Map => crate::v2::estate_diagnostics::ESTATE_MAP_TOOL,
        EstateDiagnosticsOperation::Ping => crate::v2::estate_diagnostics::ESTATE_PING_TOOL,
        EstateDiagnosticsOperation::Drain => crate::v2::estate_diagnostics::DRAIN_STATUS_TOOL,
        EstateDiagnosticsOperation::Rebuild => crate::v2::estate_diagnostics::REBUILD_STATUS_TOOL,
        EstateDiagnosticsOperation::Timing => crate::v2::estate_diagnostics::TIMING_REPORT_TOOL,
    };
    // Evaluate the upstream-release provider only for the two orientation tools.
    // The host owns rate limiting and the network boundary; calling it here for
    // every estate operation would turn one bounded probe per cache window into
    // one per tool call.
    let resolved_update_advisory = match operation {
        EstateDiagnosticsOperation::Ping | EstateDiagnosticsOperation::Status => {
            update_advisory.and_then(|p| (p)())
        }
        _ => None,
    };
    let context = crate::v2::estate_diagnostics::EstateDiagnosticsContext {
        caller_binding: registry.server_identity.clone(),
        session_id: "selected-v2-public".to_owned(),
        clock_millis: now_millis,
        build_serial: build_id.to_owned(),
        version_skew: version_skew.to_owned(),
        update_advisory: resolved_update_advisory,
    };
    let service = crate::v2::estate_diagnostics::EstateDiagnosticsService::new(
        crate::v2::estate_diagnostics_provider::SelectedEstateDiagnosticsAuthority::new(registry),
    );
    let result = match operation {
        EstateDiagnosticsOperation::Status => {
            let status = service.status(request, &context).and_then(|mut data| {
                let coordinator = registry.default.coord.lock().map_err(|_| {
                    crate::v2::estate_diagnostics::EstateDiagnosticsFailure::operational(
                        "estate_unavailable", "Selected estate coordinator lock poisoned.", true)
                })?;
                data.signals = coordinator.signal_capabilities(&registry.default.handle).map_err(|_| {
                    crate::v2::estate_diagnostics::EstateDiagnosticsFailure::operational(
                        "estate_unavailable", "Stored signal capabilities unavailable.", true)
                })?;
                Ok(data)
            });
            serialize_estate_diagnostics(status)
        },
        EstateDiagnosticsOperation::Map => serialize_estate_diagnostics(service.map(request, &context)),
        EstateDiagnosticsOperation::Ping => serialize_estate_diagnostics(service.ping(request, &context)),
        EstateDiagnosticsOperation::Drain => serialize_estate_diagnostics(service.drain(request, &context)),
        EstateDiagnosticsOperation::Rebuild => serialize_estate_diagnostics(service.rebuild(request, &context)),
        EstateDiagnosticsOperation::Timing => serialize_estate_diagnostics(service.timing(request, &context)),
    };
    match result {
        Ok(data) => crate::v2::render::success(
            tool, &data, meta, "Returned current selected-estate diagnostics.",
        ).map_err(jsonrpc_internal),
        Err(error) => Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: error.code.to_owned(),
                message: error.message,
                retryable: error.retryable,
                recovery: None,
            },
            meta,
        )),
    }
}

fn serialize_estate_diagnostics<T: Serialize>(
    result: Result<T, crate::v2::estate_diagnostics::EstateDiagnosticsFailure>,
) -> Result<serde_json::Value, crate::v2::estate_diagnostics::EstateDiagnosticsFailure> {
    result.map(|data| serde_json::to_value(data).expect("typed estate diagnostics data must serialize"))
}
