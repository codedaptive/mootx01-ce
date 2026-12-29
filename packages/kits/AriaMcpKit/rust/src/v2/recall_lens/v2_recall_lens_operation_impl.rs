//! Each recall-lens operation's public tool name and effect.
use super::{V2RecallLensOperation, LIST_LENSES_TOOL, LIST_RECIPES_TOOL, RECALL_PRECISE_TOOL};

impl V2RecallLensOperation {
    pub const fn tool_name(self) -> &'static str {
        match self {
            Self::ListLenses => LIST_LENSES_TOOL,
            Self::ListRecipes => LIST_RECIPES_TOOL,
            Self::RecallPrecise => RECALL_PRECISE_TOOL,
            Self::RecallTemporal => "moot_recall_temporal",
            Self::RecallConnected => "moot_recall_connected",
            Self::RecallScoped => "moot_recall_scoped",
            Self::RecallComposed => "moot_recall_composed",
            Self::RecallShaped => "moot_recall_shaped",
            Self::RecallDistilled => "moot_recall_distilled",
            Self::RecallVague => "moot_recall_vague",
            Self::RecallWalk => "moot_recall_walk",
            Self::LensKeystones => "moot_lens_keystones",
            Self::LensConstellation => "moot_lens_constellation",
            Self::LensFreeAssociation => "moot_lens_free_association",
            Self::LensThemeWeather => "moot_lens_theme_weather",
            Self::LensLatentThemes => "moot_lens_latent_themes",
            Self::LensBias => "moot_lens_bias",
            Self::LensDrift => "moot_lens_drift",
            Self::LensNodeMotion => "moot_lens_node_motion",
            Self::LensCohesion => "moot_lens_cohesion",
            Self::LensContradiction => "moot_lens_contradiction",
            Self::LensTrustSynthesis => "moot_lens_trust_synthesis",
            Self::LensPartialCue => "moot_lens_partial_cue",
            Self::LensAnticipate => "moot_lens_anticipate",
            Self::LensSuccessors => "moot_lens_successors",
            Self::LensOverlap => "moot_lens_overlap",
            Self::LensDivergence => "moot_lens_divergence",
            Self::LensAssociations => "moot_lens_associations",
            Self::LensConcepts => "moot_lens_concepts",
            Self::LensApriori => "moot_lens_apriori",
            Self::LensMoment => "moot_lens_moment",
            Self::LensRhythm => "moot_lens_rhythm",
            Self::LensPrecedence => "moot_lens_precedence",
            Self::LensComplexity => "moot_lens_complexity",
        }
    }

    pub const fn effect_is_read(self) -> bool {
        true
    }
}
