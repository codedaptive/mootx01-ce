use crate::v2::codec::V2InvalidArgument;

/// The refusal for a value outside a closed set: the message names the value,
/// `allowed` lists the set, and the correction names the key.
pub(super) fn unsupported_value(key: &str, value: &str, allowed: &[&str]) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' has an unsupported value '{}'.", crate::v2::codec::echo(value)))
        .allowed(allowed.iter().map(|value| (*value).to_owned()))
        .correction(format!("use a documented {key} value"))
}
