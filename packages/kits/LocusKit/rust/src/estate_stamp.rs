use persistence_kit::{StorageError, StorageResult};
use substrate_types::hlc::HLC;

use crate::clock_refusal::clock_refusal;

#[doc(hidden)]
pub fn estate_stamp(estate_text: &str, now_ms: i64) -> StorageResult<HLC> {
    crate::estate_clock::shared(estate_text)
        .lock()
        .map_err(|e| StorageError::BackendUnavailable { reason: e.to_string() })?
        .send(now_ms)
        .map_err(clock_refusal)
}

#[cfg(test)]
#[path = "estate_stamp_tests.rs"]
mod tests;
