//! The user and answer speaker sets shared by the turn and exchange logic.

/// Speaker names that represent the user side of a conversation.
///
/// Mirrors Python `KNOWN_USER_SPEAKERS = frozenset({"user", "human",
/// "customer", "interviewer"})`.
pub(super) const KNOWN_USER_SPEAKERS: &[&str] = &["user", "human", "customer", "interviewer"];

/// Speaker names that represent the answer/assistant side.
///
/// Mirrors Python `KNOWN_ANSWER_SPEAKERS = frozenset({"assistant", "agent",
/// "system", "interviewee"})`.
pub(super) const KNOWN_ANSWER_SPEAKERS: &[&str] = &["assistant", "agent", "system", "interviewee"];
