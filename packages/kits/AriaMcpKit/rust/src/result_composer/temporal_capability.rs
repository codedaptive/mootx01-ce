//! `TemporalCapability`, the structured temporal recall capability signal.

/// Structured representation of the temporal recall capability signal,
/// mirroring the `temporal:` control line for `capabilities.temporal` in
/// structuredContent. Absent when no temporal narration applies or when
/// the narration is the loose date-seeking variant (which has no
/// mode/source/grab/from/to structure).
#[derive(Debug, Clone, PartialEq)]
pub struct TemporalCapability {
    pub mode: String,
    pub source: String,
    pub grab: String,
    pub from: String,
    pub to: String,
    /// Widened days when the window was broadened; absent if not widened.
    pub widened_days: Option<i64>,
}
