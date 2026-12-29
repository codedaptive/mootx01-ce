//! `ModeSessionStateInner`: the mutable session state behind `ModeSessionState`'s Mutex.

use std::collections::HashMap;

use crate::mode_registry::ModeDeclaration;

pub(super) struct ModeSessionStateInner {
    /// Preference bitmap — bit assignments:
    ///   bit 0 = sticky_enabled        (default 1 = true)
    ///   bit 1 = configured_from_estate (default 0 = false)
    ///   bits 2-63 = reserved
    /// No Bool stored fields — bitmap pattern per fleet-wide house-style rule.
    pub(super) session_preference_bitmap: i64,
    /// How many moot tool calls between coaching blocks. 0 = off. Default: 25.
    pub(super) coaching_calls_x: usize,
    /// The last-declared mode, or None.
    pub(super) sticky_declaration: Option<ModeDeclaration>,
    /// Total calls this session.
    pub(super) total_call_count: usize,
    /// Calls per tool name.
    pub(super) tool_call_counts: HashMap<String, usize>,
    /// The previous call's tool name (for bigram tracking).
    pub(super) last_tool_name: Option<String>,
    /// Bigram frequency map.
    pub(super) bigram_counts: HashMap<String, usize>,
    pub(super) mode_attribution_counts: HashMap<String, usize>,
}
