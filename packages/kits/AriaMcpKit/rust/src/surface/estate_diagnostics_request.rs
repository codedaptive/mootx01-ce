//! `estate_diagnostics_request`: decodes the arguments of an estate diagnostics request.

use super::*;

pub(super) fn estate_diagnostics_request(
    value: &JsonValue,
) -> Result<crate::v2::estate_diagnostics::EstateDiagnosticsRequest, JSONRPCError> {
    crate::v2::estate_diagnostics::EstateDiagnosticsRequest::decode(value)
        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)
}
