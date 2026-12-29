/// Read the persisted monitoring flag of an opened stats store for the serve
/// path's telemetry wiring.
///
/// Returns the read's error text instead of a default: the caller does not wire
/// telemetry when the flag cannot be read (S-197, S-205; Swift's
/// `ResidentDaemon` skips its wiring on the same failure).
pub(crate) fn monitoring_flag_for_wiring(store: &observer_sink::StatsStore) -> Result<bool, String> {
    store.is_monitoring_enabled().map_err(|e| e.to_string())
}
