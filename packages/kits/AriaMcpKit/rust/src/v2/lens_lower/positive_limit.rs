//! An optional positive integer limit, clamped to a ceiling.

use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn positive_limit(
    request: &V2RecallLensRequest,
    key: &str,
    ceiling: usize,
) -> Result<Option<usize>, ()> {
    match request.values.get(key) {
        None => Ok(None),
        Some(V2RecallLensValue::Integer(value)) if *value >= 1 => Ok(Some((*value).min(ceiling))),
        _ => Err(()),
    }
}
