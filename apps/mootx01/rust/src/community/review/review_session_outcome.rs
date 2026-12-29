//! `ReviewSessionOutcome`: the result of `moot_community_review_session` and
//! its MCP envelope (Swift ReviewSessionOutcome and its toJSONValue).

use serde_json::{json, Value};

use super::envelope::envelope;

/// Result of `moot_community_review_session`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReviewSessionOutcome {
    /// A session was generated or retrieved. `skipped_count` is the number of
    /// review records the caller's unlock hid from it (LOCUSKIT_SPEC § B-8c,
    /// R-363): counted, never named. It travels beside the session, not inside
    /// it, so the session and its identity depend only on the drawers the
    /// caller may read.
    Session { session: Value, skipped_count: usize },
    /// Session generation is blocked by a reason code (e.g. `daemon-blocked`).
    Blocked { reason: String },
}

impl ReviewSessionOutcome {
    /// The MCP structured-result envelope.
    pub(crate) fn to_json(&self) -> Value {
        match self {
            Self::Session { session, skipped_count } => {
                envelope(json!({"outcome": "session", "session": session, "skippedCount": skipped_count}))
            }
            Self::Blocked { reason } => envelope(json!({"outcome": "blocked", "reason": reason})),
        }
    }
}

#[cfg(test)]
#[path = "review_session_outcome_tests.rs"]
mod tests;
