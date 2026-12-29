// estate_preference_key.rs: the estate-wide preferences a user can configure, their keys and defaults.

use super::EstatePreferenceValue;

/// The estate-wide preferences a user can configure. Every key reads as its
/// `default_value()` when absent or when the row holds an unrecognised string.
///
/// `as_str` is the preferences-table setting key the preference is stored under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstatePreferenceKey {
    /// The estate's fact-extraction switch; off when absent. Seeded off on
    /// populated estates by the 1.7 → 1.8 migration capsule
    /// (GENIUSLOCUSKIT_SPEC I-27). The fact-extraction gate does not read it,
    /// so a stored `"on"` never opens it: the gate reads
    /// `feature_preference.fact-extraction`
    /// (`EstateCoordinator::fact_extraction_permitted`).
    FactExtraction,
    /// Whether the consolidation daemon runs.
    Consolidation,
    /// Whether the contradiction sweep runs.
    ContradictionSweep,
    /// Whether the cross-encoder recall route may fire. The same string as
    /// `CROSS_ENCODER_ROUTE.preference_key`, which the recall router reads
    /// through the director's preference map.
    CrossEncoderRouting,
    /// Whether the maintenance daemon runs.
    Maintenance,
    /// Whether adaptive recall may adjust the recall recipe.
    AdaptiveRecall,
    /// Which extractor the fact-extraction duty uses: `Nuextract` (default)
    /// or `Apple`.
    FactExtractor,
    /// ADR-027 D2: the contradiction hunt's third candidate lane, a probe's
    /// container-mates. Off by default and never seeded: the 1.1 benchmark
    /// measures it off and on against one artifact set.
    ChestContradictionCandidates,
    /// ADR-027 D3: the recall diversity rerank treats two candidates in one
    /// container as one topic. Off by default and never seeded; a call may
    /// override it (`GLKRecallRequest::chest_diversity`).
    ChestRecallDiversity,
}

impl EstatePreferenceKey {
    /// Every key, in declaration order.
    pub const ALL: [Self; 9] = [
        Self::FactExtraction,
        Self::Consolidation,
        Self::ContradictionSweep,
        Self::CrossEncoderRouting,
        Self::Maintenance,
        Self::AdaptiveRecall,
        Self::FactExtractor,
        Self::ChestContradictionCandidates,
        Self::ChestRecallDiversity,
    ];

    /// The preferences-table setting key this switch is stored under.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FactExtraction => "fact_extraction",
            Self::Consolidation => "consolidation",
            Self::ContradictionSweep => "contradiction_sweep",
            Self::CrossEncoderRouting => "cross_encoder_routing",
            Self::Maintenance => "maintenance",
            Self::AdaptiveRecall => "adaptive_recall",
            Self::FactExtractor => "fact_extractor",
            Self::ChestContradictionCandidates => "chest_contradiction_candidates",
            Self::ChestRecallDiversity => "chest_recall_diversity",
        }
    }

    /// The values this key accepts. The switches take `On`/`Off`; the
    /// extractor choice takes the engine names.
    pub fn allowed_values(self) -> &'static [EstatePreferenceValue] {
        match self {
            Self::FactExtractor => &[EstatePreferenceValue::Nuextract, EstatePreferenceValue::Apple],
            _ => &[EstatePreferenceValue::On, EstatePreferenceValue::Off],
        }
    }

    /// What an absent or unrecognised stored value reads as: `On` for the five
    /// seeded switches, `Off` for `FactExtraction` and the two chest switches,
    /// `Nuextract` for the extractor choice.
    pub fn default_value(self) -> EstatePreferenceValue {
        match self {
            Self::FactExtractor => EstatePreferenceValue::Nuextract,
            Self::FactExtraction | Self::ChestContradictionCandidates | Self::ChestRecallDiversity => EstatePreferenceValue::Off,
            _ => EstatePreferenceValue::On,
        }
    }

    /// Decode a setting key. Returns `None` for a string that names no
    /// preference.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.as_str() == s)
    }
}
