// dreaming_cycle/explicit_diary_reward_source.rs
//
// The `ExplicitDiaryRewardSource` struct.

use super::RewardSource;

/// The explicit diary reward: `DiaryEntry.reward` (NEURONKIT_SPEC § 9
/// C-15). Reads explicit quality scores keyed by `RecallTraceItem.target`
/// and returns the explicit score when present.
///
/// PRECEDENCE: explicit reward from `DiaryEntry.reward` takes priority over
/// the implicit trace-derived signal. When no explicit reward is keyed for a
/// target the fallback source (`RecallTraceRewardSource`) is consulted, so
/// existing recall-trace behaviour is preserved for rows without an explicit
/// reward.
///
/// The caller supplies a keyed lookup so this source stays deterministic and
/// free of substrate I/O — the daemon pre-reads diary entries via its
/// `DreamingSubstrateReader` seam and passes the reward map here.
pub struct ExplicitDiaryRewardSource {
    /// Explicit rewards by drawer target ID. Populated from
    /// `DiaryEntry.reward` for entries linked to a target drawer.
    pub rewards_by_target: std::collections::BTreeMap<String, f32>,
    /// Fallback source when `rewards_by_target` has no entry for a target.
    /// Default: `RecallTraceRewardSource`.
    pub fallback: Box<dyn RewardSource + Send + Sync>,
}
