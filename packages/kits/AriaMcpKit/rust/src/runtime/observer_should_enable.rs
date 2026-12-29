/// Decide whether the resident observer should be enabled, from config.
///
/// Enabled when EITHER the `ARIA_MCP_OBSERVER` env var is truthy ("1", "true",
/// "yes", "on", case-insensitive) OR the persisted store monitoring flag is on.
/// The env var is the operator's explicit opt-in; the store flag is moot-mgr's
/// broadcast signal.
pub fn observer_should_enable(store_flag: bool) -> bool {
    if env_observer_enabled() {
        return true;
    }
    store_flag
}

/// Parse `ARIA_MCP_OBSERVER` as a boolean opt-in. Truthy: "1", "true", "yes",
/// "on" (case-insensitive). Absent/empty/other → false.
fn env_observer_enabled() -> bool {
    match std::env::var("ARIA_MCP_OBSERVER") {
        Ok(raw) => matches!(raw.to_lowercase().as_str(), "1" | "true" | "yes" | "on"),
        Err(_) => false,
    }
}
