// dreaming_cycle/auto_reindex_vocab_growth_fraction.rs
//
// The `AUTO_REINDEX_VOCAB_GROWTH_FRACTION` constant.

/// Fractional vocabulary growth that triggers an auto-reindex (0.10). The trigger fires on vocabulary
/// drift, not raw chunk count: distributional bases freeze their vocabulary, so
/// novel terms going OOV is what degrades dense recall. Proportional, so a large
/// corpus tolerates more absolute drift before the expensive full retrain.
pub const AUTO_REINDEX_VOCAB_GROWTH_FRACTION: f64 = 0.10;
