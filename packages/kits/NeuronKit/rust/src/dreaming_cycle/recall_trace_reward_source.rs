// dreaming_cycle/recall_trace_reward_source.rs
//
// The `RecallTraceRewardSource` struct.

/// The implicit recall-trace reward: `used → 1.0`, otherwise `0.0` (C-15).
/// Derivation per NEURONKIT_SPEC § 9 C-15. Default wiring; callers
/// that do not set `DiaryEntry.reward` continue to use this source.
pub struct RecallTraceRewardSource;
