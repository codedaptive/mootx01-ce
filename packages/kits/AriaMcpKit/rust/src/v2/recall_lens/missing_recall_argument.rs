use crate::v2::codec::V2InvalidArgument;

/// A required recall argument that is absent: the shared decoder's message,
/// no correction.
pub(super) fn missing_recall_argument(key: &str) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{key}"), format!("Missing required argument '{key}'."))
}
