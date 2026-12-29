use std::sync::Arc;

/// Read one on/off estate preference through the coordinator. `None` when
/// the lock is poisoned or the read fails; the caller treats `None` as Off
/// so a preference that cannot be read never schedules its signal.
pub(crate) fn read_estate_preference(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: &genius_locus_kit::EstateHandle,
    key: genius_locus_kit::EstatePreferenceKey,
) -> Option<genius_locus_kit::EstatePreferenceValue> {
    let coord_guard = coord.lock().ok()?;
    coord_guard.provisioned_preference(handle, key).ok()
}
