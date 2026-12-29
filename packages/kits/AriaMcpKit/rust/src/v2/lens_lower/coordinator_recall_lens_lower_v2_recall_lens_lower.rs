//! `V2RecallLensLower` for `CoordinatorRecallLensLower`: routes each operation to its lens.

use crate::v2::recall_lens::{
    V2RecallLensAdmission, V2RecallLensError, V2RecallLensLower, V2RecallLensOperation,
    V2RecallLensRequest, V2RecallLensResult,
};

use super::CoordinatorRecallLensLower;

impl V2RecallLensLower for CoordinatorRecallLensLower {
    fn execute(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        match request.operation {
            V2RecallLensOperation::RecallShaped if request.selected_signal().is_some() => self.selected_recall_shaped(admission, request),
            V2RecallLensOperation::LensKeystones => self.keystones(admission, request),
            V2RecallLensOperation::LensConstellation => self.constellation(admission, request),
            V2RecallLensOperation::LensFreeAssociation => self.free_association(admission, request),
            V2RecallLensOperation::LensThemeWeather => self.theme_weather(admission, request),
            V2RecallLensOperation::LensLatentThemes => self.latent_themes(admission, request),
            V2RecallLensOperation::LensBias => self.bias(admission, request),
            V2RecallLensOperation::LensDrift => self.drift(admission, request),
            V2RecallLensOperation::LensCohesion => self.cohesion(admission, request),
            V2RecallLensOperation::LensContradiction => self.contradiction(admission, request),
            V2RecallLensOperation::LensTrustSynthesis => self.trust_synthesis(admission, request),
            V2RecallLensOperation::LensPartialCue => self.partial_cue(admission, request),
            V2RecallLensOperation::LensAnticipate => self.anticipate(admission, request),
            V2RecallLensOperation::LensNodeMotion => self.node_motion(admission, request),
            V2RecallLensOperation::LensSuccessors => self.successors(admission, request),
            V2RecallLensOperation::LensOverlap => self.overlap(admission, request),
            V2RecallLensOperation::LensDivergence => self.divergence(admission, request),
            V2RecallLensOperation::LensAssociations => self.associations(admission, request),
            V2RecallLensOperation::LensConcepts => self.concepts(admission, request),
            V2RecallLensOperation::LensApriori => self.apriori(admission, request),
            V2RecallLensOperation::LensMoment => self.moment(admission, request),
            V2RecallLensOperation::LensRhythm => self.rhythm(admission, request),
            V2RecallLensOperation::LensPrecedence => self.precedence(admission, request),
            V2RecallLensOperation::LensComplexity => self.complexity(admission, request),
            _ => Err(V2RecallLensError::Unavailable),
        }
    }
}
