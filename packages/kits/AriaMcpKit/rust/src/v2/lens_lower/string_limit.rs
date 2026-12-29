//! A positive limit carried as a string, clamped to a ceiling.

use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn string_limit(
    request: &V2RecallLensRequest,
    key: &str,
    default: usize,
    ceiling: usize,
) -> Result<usize, ()> {
    let Some(value) = request.values.get(key) else {
        return Ok(default);
    };
    let V2RecallLensValue::String(value) = value else {
        return Err(());
    };
    let value = value.parse::<usize>().map_err(|_| ())?;
    if value == 0 {
        return Err(());
    }
    Ok(value.min(ceiling))
}
