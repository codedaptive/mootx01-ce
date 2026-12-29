//! `project_data`: the typed lower receipt as the operation's v2 wire schema.

use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensResult};

use super::project_lens_anticipate::project_lens_anticipate;
use super::project_lens_apriori::project_lens_apriori;
use super::project_lens_associations::project_lens_associations;
use super::project_lens_bias::project_lens_bias;
use super::project_lens_cohesion::project_lens_cohesion;
use super::project_lens_complexity::project_lens_complexity;
use super::project_lens_concepts::project_lens_concepts;
use super::project_lens_constellation::project_lens_constellation;
use super::project_lens_contradiction::project_lens_contradiction;
use super::project_lens_divergence::project_lens_divergence;
use super::project_lens_drift::project_lens_drift;
use super::project_lens_free_association::project_lens_free_association;
use super::project_lens_keystones::project_lens_keystones;
use super::project_lens_latent_themes::project_lens_latent_themes;
use super::project_lens_moment::project_lens_moment;
use super::project_lens_node_motion::project_lens_node_motion;
use super::project_lens_overlap::project_lens_overlap;
use super::project_lens_partial_cue::project_lens_partial_cue;
use super::project_lens_precedence::project_lens_precedence;
use super::project_lens_rhythm::project_lens_rhythm;
use super::project_lens_successors::project_lens_successors;
use super::project_lens_theme_weather::project_lens_theme_weather;
use super::project_lens_trust_synthesis::project_lens_trust_synthesis;
use super::project_recall_shaped::project_recall_shaped;

/// Project the typed lower receipt into the exact operation-specific v2 data
/// schema. The lower rows stay transport-neutral; this is the only wire-shape
/// conversion and it never consumes a rendered result.
pub fn project_data(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    match result.operation {
        V2RecallLensOperation::RecallShaped => project_recall_shaped(result),
        V2RecallLensOperation::LensKeystones => project_lens_keystones(result),
        V2RecallLensOperation::LensConstellation => project_lens_constellation(result),
        V2RecallLensOperation::LensFreeAssociation => project_lens_free_association(result),
        V2RecallLensOperation::LensThemeWeather => project_lens_theme_weather(result),
        V2RecallLensOperation::LensLatentThemes => project_lens_latent_themes(result),
        V2RecallLensOperation::LensBias => project_lens_bias(result),
        V2RecallLensOperation::LensDrift => project_lens_drift(result),
        V2RecallLensOperation::LensCohesion => project_lens_cohesion(result),
        V2RecallLensOperation::LensContradiction => project_lens_contradiction(result),
        V2RecallLensOperation::LensTrustSynthesis => project_lens_trust_synthesis(result),
        V2RecallLensOperation::LensPartialCue => project_lens_partial_cue(result),
        V2RecallLensOperation::LensAnticipate => project_lens_anticipate(result),
        V2RecallLensOperation::LensNodeMotion => project_lens_node_motion(result),
        V2RecallLensOperation::LensSuccessors => project_lens_successors(result),
        V2RecallLensOperation::LensOverlap => project_lens_overlap(result),
        V2RecallLensOperation::LensDivergence => project_lens_divergence(result),
        V2RecallLensOperation::LensAssociations => project_lens_associations(result),
        V2RecallLensOperation::LensConcepts => project_lens_concepts(result),
        V2RecallLensOperation::LensApriori => project_lens_apriori(result),
        V2RecallLensOperation::LensMoment => project_lens_moment(result),
        V2RecallLensOperation::LensRhythm => project_lens_rhythm(result),
        V2RecallLensOperation::LensPrecedence => project_lens_precedence(result),
        V2RecallLensOperation::LensComplexity => project_lens_complexity(result),
        _ => Err(()),
    }
}
