//! `CoachingSnapshot`: an immutable copy of the session's call counters.

use std::collections::HashMap;

/// Immutable snapshot of per-session call counters, passed to `PeriodicCoach`
/// for deterministic block rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct CoachingSnapshot {
    /// Total moot tool calls this session.
    pub total_calls: usize,
    /// Calls per tool name.
    pub tool_counts: HashMap<String, usize>,
    /// Bigram counts: "toolA→toolB" → count.
    pub bigram_counts: HashMap<String, usize>,
    /// Mode attribution counts: mode name → calls attributed to that mode.
    pub mode_attribution_counts: HashMap<String, usize>,
}
