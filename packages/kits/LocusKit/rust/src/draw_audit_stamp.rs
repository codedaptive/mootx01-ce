//! One audit stamp drawn from the store's hybrid logical clock generator, for
//! `DrawerStoreCore::draw_audit_stamp`. A poisoned generator lock is refused as
//! `LocusKitError::DatabaseUnavailable`; an exhausted generator as
//! `LocusKitError::HlcCounterExhausted` (R-295), with nothing drawn.

use std::sync::Mutex;

use substrate_types::hlc::{HLCGenerator, HLC};

use crate::error::LocusKitError;

pub(crate) fn draw_audit_stamp(
    hlc: &Mutex<HLCGenerator>,
    now_millis: i64,
) -> Result<HLC, LocusKitError> {
    crate::stamp::stamp(&mut *hlc.lock().map_err(|e| LocusKitError::DatabaseUnavailable(e.to_string()))?, now_millis)
}

#[cfg(test)]
#[path = "draw_audit_stamp_tests.rs"]
mod tests;
