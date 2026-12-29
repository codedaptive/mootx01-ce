use std::collections::{BTreeMap, BTreeSet};

use serving_lib::JsonValue;

use super::argument_path::argument_path;
use super::echo::echo;
use super::v2_decode_result::V2DecodeResult;
use super::v2_invalid_argument::V2InvalidArgument;

/// Reject unknown fields without altering the caller's object. The first
/// unknown key in sorted order is reported; a
/// `BTreeMap` iterates its keys sorted.
pub fn reject_unknown_fields<'a>(
    object: &BTreeMap<String, JsonValue>,
    allowed: impl IntoIterator<Item = &'a str>,
) -> V2DecodeResult<()> {
    let allowed: BTreeSet<&str> = allowed.into_iter().collect();
    if let Some(key) = object.keys().find(|key| !allowed.contains(key.as_str())) {
        return Err(V2InvalidArgument::new(argument_path(key), format!("Unknown argument '{}'.", echo(key)))
            .allowed(allowed.iter().map(|key| (*key).to_owned()))
            .correction("Remove the argument or use one of the declared keys."));
    }
    Ok(())
}
