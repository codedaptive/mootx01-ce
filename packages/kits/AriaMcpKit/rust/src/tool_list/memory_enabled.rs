//! `memory_enabled`: whether the Anthropic memory adapter tool is on.

/// True when the Anthropic memory adapter tool is enabled.
///
/// Opt-in: requires `MOOTX01_MEMORY_TOOL=1`.
/// Default (absent or any value other than "1") is OFF.
pub fn memory_enabled() -> bool {
    std::env::var("MOOTX01_MEMORY_TOOL")
        .map(|v| v == "1")
        .unwrap_or(false)
}
