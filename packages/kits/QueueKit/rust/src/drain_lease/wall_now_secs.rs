// wall_now_secs: wall-clock seconds for lease timestamps (infrastructure only).

/// Wall-clock epoch seconds for lease timestamps. Infrastructure only: not
/// used in the deterministic drain engine.
pub fn wall_now_secs() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
