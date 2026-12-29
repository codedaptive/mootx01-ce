use super::argument_path::argument_path;
use super::v2_invalid_argument::V2InvalidArgument;

/// A required argument that is absent or null. Crate-visible so the memory
/// tool's path guard words an absent path as the shared decoder does.
pub(crate) fn missing(key: &str) -> V2InvalidArgument {
    V2InvalidArgument::new(argument_path(key), format!("Missing required argument '{key}'."))
        .correction(format!("Provide a non-null value for {key}."))
}
