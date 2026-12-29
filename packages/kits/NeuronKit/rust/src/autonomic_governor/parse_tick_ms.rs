// autonomic_governor/parse_tick_ms.rs
//
// The `parse_tick_ms` function, with its private helper `DEFAULT_TICK_MS`.

// ── Default constants ─────────────────────────────────────────────────────────

/// Default base-tick interval in milliseconds when `MOOTX01_BRAIN_TICK_MS`
/// is absent or invalid.
const DEFAULT_TICK_MS: u64 = 5_000;

// ── Env config ────────────────────────────────────────────────────────────────

/// Parse `MOOTX01_BRAIN_TICK_MS` from the environment. Falls back to
/// `DEFAULT_TICK_MS` on absence or parse failure (with a stderr note).
pub(super) fn parse_tick_ms() -> u64 {
    let raw = std::env::var("MOOTX01_BRAIN_TICK_MS").unwrap_or_default();
    if raw.is_empty() {
        return DEFAULT_TICK_MS;
    }
    match raw.parse::<u64>() {
        Ok(v) if v > 0 => v,
        _ => {
            eprintln!(
                "AutonomicGovernor: MOOTX01_BRAIN_TICK_MS={raw:?} invalid; using {DEFAULT_TICK_MS}ms default"
            );
            DEFAULT_TICK_MS
        }
    }
}
