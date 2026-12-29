//! `cognition_catalog_request`: decodes the arguments of a cognition catalog request.

use super::*;

pub(super) fn cognition_catalog_request(
    value: &JsonValue,
) -> Result<crate::v2::cognition_catalog::CognitionCatalogRequest, JSONRPCError> {
    crate::v2::cognition_catalog::CognitionCatalogRequest::decode(value)
        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)
}
