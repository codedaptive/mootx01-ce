use super::argument_path::argument_path;
use super::v2_invalid_argument::V2InvalidArgument;

/// A present argument of the wrong JSON type (`expected` is `string`,
/// `boolean` or `integer`). Public so an operation with its own key loop
/// words a wrong type as the shared decoder does.
pub fn invalid_scalar(key: &str, expected: &str) -> V2InvalidArgument {
    // "an integer", "a string", "a boolean".
    let article = if expected == "integer" { "an" } else { "a" };
    V2InvalidArgument::new(argument_path(key), format!("Argument '{key}' must be {article} {expected}."))
        .correction(format!("Provide {key} as {article} {expected}."))
}
