use std::sync::Mutex;

use super::EstateDutyState;

/// Locks a duty cell. The cell only ever holds one whole `EstateDutyState`, so a
/// poisoned lock still holds a valid value, and it is read rather than panicked on.
pub(super) fn duty_guard(cell: &Mutex<EstateDutyState>) -> std::sync::MutexGuard<'_, EstateDutyState> {
    match cell.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
