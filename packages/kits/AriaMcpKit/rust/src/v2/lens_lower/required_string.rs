//! A string lens argument the call must carry.

use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn required_string<'a>(request: &'a V2RecallLensRequest, key: &str) -> Result<&'a str, ()> {
    match request.values.get(key) {
        Some(V2RecallLensValue::String(value)) => Ok(value),
        _ => Err(()),
    }
}
