import Foundation

/// What the selected-Tiny chain reports to an observer
/// (`FactExtractionObserver`). `modelCall` is sent as each model call
/// returns, in the prefetch or in the extraction, so its order is the order
/// the models ran. `record`, `generation` and `judged` are sent once per
/// extraction of a source request, in send order, carrying the answer the
/// extraction used and the seconds its model call took (kept from a prefetch
/// when the prefetch ran it).
public enum FactExtractionObservation: Sendable, Equatable {
    /// A model call returned: one finder pass over a record's spans, one Tiny
    /// generation, or one judge score.
    case modelCall(stage: FactExtractionStage, seconds: Double)
    /// A source request's spans (scalar offsets into the request's text), its
    /// route with the router's decision, and the seconds its finder passes took
    /// in all.
    case record(sourceID: String, spans: [FactTemplateSourceSpan], route: FactRouteExplanation, finderSeconds: Double)
    /// One routed entry: the span index, the selection, the prompt, the raw
    /// output (nil for a subdivision request, refused as `incomplete_output`),
    /// the generation's seconds and the parser's result for it (accepted rows
    /// and named refusals, before a repeat of an earlier entry's candidate is
    /// dropped).
    case generation(sourceID: String, span: Int, selection: FactTemplateSelection, prompt: String, raw: String?,
                    seconds: Double, accepted: [FactParsedRow], refusals: [String])
    /// One candidate the judge scored (a repeat is never scored): its span,
    /// selection and fields, the confidence the judge gave and the seconds the
    /// score took.
    case judged(sourceID: String, span: Int, selection: FactTemplateSelection, fields: [String: String],
                confidence: Double, seconds: Double)
}
