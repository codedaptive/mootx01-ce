// autonomic_governor/parse_topology_cadence_ms.rs
//
// The `parse_topology_cadence_ms` function, with its private helper `DEFAULT_TOPOLOGY_CADENCE_MS`.

/// Default topology snapshot cadence in milliseconds (300 000 = 5 minutes).
/// Override with `MOOTX01_TOPOLOGY_CADENCE_SECONDS` env var.
const DEFAULT_TOPOLOGY_CADENCE_MS: u64 = 300_000;

/// Parse `MOOTX01_TOPOLOGY_CADENCE_SECONDS` from the environment.
/// Falls back to `DEFAULT_TOPOLOGY_CADENCE_MS` (300 s) on absence or failure.
pub(super) fn parse_topology_cadence_ms() -> u64 {
    let raw = std::env::var("MOOTX01_TOPOLOGY_CADENCE_SECONDS").unwrap_or_default();
    if raw.is_empty() {
        return DEFAULT_TOPOLOGY_CADENCE_MS;
    }
    match raw.parse::<u64>() {
        Ok(secs) => secs * 1000,
        _ => {
            eprintln!(
                "AutonomicGovernor: MOOTX01_TOPOLOGY_CADENCE_SECONDS={raw:?} invalid; using default"
            );
            DEFAULT_TOPOLOGY_CADENCE_MS
        }
    }
}
