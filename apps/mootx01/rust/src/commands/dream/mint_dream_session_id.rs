//! commands/dream/mint_dream_session_id.rs — `mint_dream_session_id`, the per-command REM session id.

/// Mints the session id this dream command passes to every REM cycle marker
/// (R-149): once per command, the lowercase hyphenated 8-4-4-4-12 form of a
/// uuid v4. The access surface mints it because AriaMcpKit and NeuronKit take
/// the session id as a parameter and never generate one (R-139). The instance
/// token in `run` is a separate value and does not change.
pub(super) fn mint_dream_session_id() -> String {
    // uuid's hyphenated Display is lowercase hex, so no case folding is needed.
    uuid::Uuid::new_v4().hyphenated().to_string()
}
