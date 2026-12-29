//! `BorderlineContradiction`: A pair the screen found suspicious but below the auto-propose bar —
//! the agent-adjudication feed.

/// A pair the screen found suspicious but below the auto-propose bar —
/// the agent-adjudication feed.
#[derive(Debug, Clone, PartialEq)]
pub struct BorderlineContradiction {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    pub cue_kind: String,
    pub score: f32,
    pub source_snippet: String,
    pub target_snippet: String,
}
