//! A UUID lens argument the call must carry.

use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn required_uuid(request: &V2RecallLensRequest, key: &str) -> Result<uuid::Uuid, ()> {
    match request.values.get(key) {
        Some(V2RecallLensValue::Uuid(value)) => Ok(*value),
        _ => Err(()),
    }
}
