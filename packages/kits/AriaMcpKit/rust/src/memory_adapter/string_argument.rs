//! `string_argument`, the optional string argument decoder of the adapter commands.

use serving_lib::{JSONRPCError, JsonValue};
use crate::v2::codec::{optional_string, V2InvalidArgument};
use std::collections::BTreeMap;

/// A string argument: a present value of another type (null included) is the
/// shared -32602; absent is `None`.
pub(super) fn string_argument<'a>(args: &'a BTreeMap<String, JsonValue>, key: &str) -> Result<Option<&'a str>, JSONRPCError> {
    optional_string(args, key).map_err(V2InvalidArgument::into_jsonrpc_error)
}
