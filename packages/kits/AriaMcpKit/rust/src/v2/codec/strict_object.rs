use std::collections::{BTreeMap, BTreeSet};

use serving_lib::JsonValue;

use super::not_an_object::not_an_object;
use super::reject_unknown_fields::reject_unknown_fields;
use super::v2_decode_result::V2DecodeResult;

/// Require an object and reject fields outside the operation's declared keys.
pub fn strict_object<'a>(
    value: &'a JsonValue,
    allowed: impl IntoIterator<Item = &'a str>,
) -> V2DecodeResult<&'a BTreeMap<String, JsonValue>> {
    let allowed: BTreeSet<&str> = allowed.into_iter().collect();
    let object = value.as_object().ok_or_else(|| not_an_object(allowed.iter().copied()))?;
    reject_unknown_fields(object, allowed)?;
    Ok(object)
}
