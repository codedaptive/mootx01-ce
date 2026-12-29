//! An optional string lens argument.

use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn optional_string<'a>(request: &'a V2RecallLensRequest, key: &str) -> Result<Option<&'a str>, ()> {
    match request.values.get(key) {
        None => Ok(None),
        Some(V2RecallLensValue::String(value)) => Ok(Some(value)),
        _ => Err(()),
    }
}
