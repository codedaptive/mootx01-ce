use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

/// One message and correction for a limit below 1 or beyond the platform integer.
pub(super) fn positive_limit(value: Option<i64>, key: &str) -> V2DecodeResult<Option<usize>> {
    let invalid = || V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an integer of at least 1."))
        .correction(format!("Provide a positive integer {key}."));
    match value {
        None => Ok(None),
        Some(value) if value > 0 => usize::try_from(value).map(Some).map_err(|_| invalid()),
        Some(_) => Err(invalid()),
    }
}
