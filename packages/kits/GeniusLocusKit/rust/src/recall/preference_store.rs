// PreferenceStore: the per-estate learned preference store the director reads.

/// Store of learned per-drawer preference scores for one estate.
///
/// Implementations hold pre-trained Bradley-Terry or RecallTrace preference
/// weights built by the training daemon. The director queries this store for
/// candidate-frontier lookups only — no synchronous model retraining occurs at
/// recall time (spec §15).
///
/// When no implementation is registered for an estate the preference column
/// remains 0.0, which is correct and not an error.
pub trait PreferenceStore: Send + Sync {
    /// Return the preference score for the given drawer ID.
    ///
    /// Returns 0.0 when the drawer is not in the store. Must not trigger any
    /// synchronous preference model update.
    fn preference_score(&self, drawer_id: &str) -> f32;
}
