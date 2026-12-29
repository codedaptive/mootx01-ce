use crate::v2::codec::V2InvalidArgument;

/// The refusal of `path` (given bare; the `$.` prefix is added here) with `message`.
pub(super) fn refuse(path: &str, message: &str) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{path}"), format!("Argument '{path}' {message}."))
}
