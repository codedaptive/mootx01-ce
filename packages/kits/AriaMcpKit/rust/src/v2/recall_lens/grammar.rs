//! Picks each recall-lens operation's argument grammar.
use super::grammar_type::Grammar;
use super::lens_scope_grammars::{ANCHOR, ANTICIPATE, ASSOCIATION, BIAS, DATASET, DRIFT, ESTATE, KEYSTONES, LIMIT, MEMORY, WING};
use super::lens_window_grammars::{ASSOCIATIONS, COMPARISON, COMPLEXITY, CONCEPTS, MOMENT, PRECEDENCE, RHYTHM, SUCCESSORS};
use super::recall_grammars::{COMPOSED, CONNECTED, DISTILLED_RECALL, LIST, PRECISE, RECALL, SCOPED, SHAPED, TEMPORAL};
use super::V2RecallLensOperation;

pub(super) fn grammar(operation: V2RecallLensOperation) -> &'static Grammar {
    match operation {
        V2RecallLensOperation::ListLenses | V2RecallLensOperation::ListRecipes => &LIST,
        V2RecallLensOperation::RecallPrecise => &PRECISE,
        V2RecallLensOperation::RecallTemporal => &TEMPORAL,
        V2RecallLensOperation::RecallConnected => &CONNECTED,
        V2RecallLensOperation::RecallScoped => &SCOPED,
        V2RecallLensOperation::RecallComposed => &COMPOSED,
        V2RecallLensOperation::RecallShaped => &SHAPED,
        V2RecallLensOperation::RecallDistilled => &DISTILLED_RECALL,
        V2RecallLensOperation::RecallVague
        | V2RecallLensOperation::RecallWalk => &RECALL,
        V2RecallLensOperation::LensKeystones => &KEYSTONES,
        V2RecallLensOperation::LensConstellation => &WING,
        V2RecallLensOperation::LensFreeAssociation => &ASSOCIATION,
        V2RecallLensOperation::LensThemeWeather
        | V2RecallLensOperation::LensLatentThemes
        | V2RecallLensOperation::LensContradiction => &ESTATE,
        V2RecallLensOperation::LensBias => &BIAS,
        V2RecallLensOperation::LensDrift => &DRIFT,
        V2RecallLensOperation::LensNodeMotion => &MEMORY,
        V2RecallLensOperation::LensCohesion => &DATASET,
        V2RecallLensOperation::LensTrustSynthesis | V2RecallLensOperation::LensApriori => &LIMIT,
        V2RecallLensOperation::LensPartialCue => &ANCHOR,
        V2RecallLensOperation::LensAnticipate => &ANTICIPATE,
        V2RecallLensOperation::LensSuccessors => &SUCCESSORS,
        V2RecallLensOperation::LensOverlap | V2RecallLensOperation::LensDivergence => &COMPARISON,
        V2RecallLensOperation::LensAssociations => &ASSOCIATIONS,
        V2RecallLensOperation::LensConcepts => &CONCEPTS,
        V2RecallLensOperation::LensMoment => &MOMENT,
        V2RecallLensOperation::LensRhythm => &RHYTHM,
        V2RecallLensOperation::LensPrecedence => &PRECEDENCE,
        V2RecallLensOperation::LensComplexity => &COMPLEXITY,
    }
}
