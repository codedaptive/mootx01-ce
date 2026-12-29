//! `ModeSessionState`'s coaching reads: the cadence check, the counter snapshot and the sticky answer mode.

use super::{CoachingSnapshot, ModeSessionState};

impl ModeSessionState {
    /// Returns true when coaching should fire for this call count.
    ///
    /// Must be called AFTER `record_call` so total_call_count reflects the current call.
    pub fn should_coach(&self) -> bool {
        let inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        if inner.coaching_calls_x == 0 {
            return false;
        }
        inner.total_call_count % inner.coaching_calls_x == 0
    }

    /// Return an immutable snapshot for deterministic block rendering.
    pub fn snapshot(&self) -> CoachingSnapshot {
        let inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        CoachingSnapshot {
            total_calls: inner.total_call_count,
            tool_counts: inner.tool_call_counts.clone(),
            bigram_counts: inner.bigram_counts.clone(),
            mode_attribution_counts: inner.mode_attribution_counts.clone(),
        }
    }

    /// Return the current sticky Recall variant's answer mode raw value, or None
    /// when no sticky Recall=<variant> is set.
    ///
    /// Called by the mode concern's pre-decode transform hook in
    /// `aria_v2_pre_decode_registrations` to inject `answer` into `moot_memory_search`
    /// arguments when the per-call `answer` arg is absent.
    pub fn sticky_recall_answer_mode(&self) -> Option<&'static str> {
        let inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        inner.sticky_declaration
            .as_ref()
            .and_then(|d| d.recognized_recall_variant())
            .map(|v| v.answer_mode_raw_value())
    }
}
