use std::collections::BTreeMap;

use super::{FactExtractionStage, FactParsedRow, FactRouteExplanation};
use crate::{FactTemplateSelection, FactTemplateSourceSpan};

/// What the selected-Tiny chain reports (`FactExtractionObserver`).
/// `ModelCall` is sent as each model call returns, in the prefetch or in the
/// extraction, so its order is the order the models ran. `Record`,
/// `Generation` and `Judged` are sent once per extraction of a source
/// request, in send order, carrying the answer the extraction used and the
/// seconds its model call took (kept from a prefetch when the prefetch ran
/// it). Swift: `FactExtractionObservation`.
#[derive(Debug, Clone, PartialEq)]
pub enum FactExtractionObservation {
    /// A model call returned: one finder pass over a record's spans, one Tiny
    /// generation, or one judge score.
    ModelCall { stage: FactExtractionStage, seconds: f64 },
    /// A source request's spans (scalar offsets into the request's text), its
    /// route with the router's decision, and the seconds its finder passes
    /// took in all.
    Record { source_id: String, spans: Vec<FactTemplateSourceSpan>, route: FactRouteExplanation, finder_seconds: f64 },
    /// One routed entry: the span index, the selection, the prompt, the raw
    /// output (`None` for a subdivision request, refused as
    /// `incomplete_output`), the generation's seconds and the parser's result
    /// for it (accepted rows and named refusals, before a repeat of an earlier
    /// entry's candidate is dropped).
    Generation {
        source_id: String,
        span: usize,
        selection: FactTemplateSelection,
        prompt: String,
        raw: Option<String>,
        seconds: f64,
        accepted: Vec<FactParsedRow>,
        refusals: Vec<String>,
    },
    /// One candidate the judge scored (a repeat is never scored): its span,
    /// selection and fields, the confidence the judge gave and the seconds the
    /// score took.
    Judged {
        source_id: String,
        span: usize,
        selection: FactTemplateSelection,
        fields: BTreeMap<String, String>,
        confidence: f64,
        seconds: f64,
    },
}
