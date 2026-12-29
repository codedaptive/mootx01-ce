//! The four selected-estate diagnostics.

use serde_json::{Map, Value};

use super::super::call::Call;
use super::super::{CONTRACT_VERSION, PROVIDER_NAME};
use super::decode;

/// The selected-estate diagnostics, reported under the provider's contract
/// version with no version-skew or update advisory. The meta names the
/// provider, the session and the observation time, as Swift's does.
pub(super) fn run(call: &Call<'_>, arguments: &Map<String, Value>) -> Result<Value, String> {
    use crate::v2::estate_diagnostics::{EstateDiagnosticsOperation, EstateDiagnosticsRequest};
    let operation = match call.name {
        "moot_estate_status" => EstateDiagnosticsOperation::Status,
        "moot_drain_status" => EstateDiagnosticsOperation::Drain,
        "moot_rebuild_status" => EstateDiagnosticsOperation::Rebuild,
        _ => EstateDiagnosticsOperation::Timing,
    };
    let request = decode(arguments, EstateDiagnosticsRequest::decode)?;
    let mut result = crate::surface::execute_estate_diagnostics(
        operation, request, call.host.registry, *CONTRACT_VERSION, call.now_millis, "", None, &call.meta,
    )
    .map_err(|error| error.message)?;
    if let Some(meta) = result.get_mut("structuredContent")
        .and_then(|structured| structured.get_mut("meta"))
        .and_then(Value::as_object_mut)
    {
        meta.insert("server_identity".to_owned(), Value::String((*PROVIDER_NAME).to_owned()));
        meta.insert("session_id".to_owned(), Value::String(call.session.key.clone()));
        meta.insert("observed_at".to_owned(), Value::String(crate::surface::epoch_millis_to_rfc3339(call.now_millis)));
    }
    Ok(result)
}
