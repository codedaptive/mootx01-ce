//! The exactly-one-of groups of an input schema.

use serde_json::{Map, Value};

use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

use super::strings;

/// Every mutually exclusive group (the schema's `oneOf`, and each `oneOf`
/// under `allOf`) must match exactly one alternative.
pub(super) fn check_exclusive_groups(schema: &Value, arguments: &Map<String, Value>) -> V2DecodeResult<()> {
    let nested = schema["allOf"].as_array().into_iter().flatten().map(|group| &group["oneOf"]);
    for alternatives in std::iter::once(&schema["oneOf"]).chain(nested).filter_map(Value::as_array) {
        let matched = alternatives
            .iter()
            .filter(|alternative| {
                strings(&alternative["required"]).all(|key| arguments.contains_key(key))
                    && strings(&alternative["not"]["required"]).all(|key| !arguments.contains_key(key))
            })
            .count();
        if matched != 1 {
            let mut keys: Vec<&str> =
                alternatives.iter().flat_map(|alternative| strings(&alternative["required"])).collect();
            keys.sort_unstable();
            return Err(V2InvalidArgument::new(keys.join("|"), format!("Provide exactly one of {}.", keys.join(", ")))
                .code("conflicting_arguments")
                .allowed(keys.iter().map(|key| (*key).to_owned()))
                .correction("Remove the conflicting argument or provide one required argument."));
        }
    }
    Ok(())
}
