import Foundation
import FactExtractionKit

/// Tiny extraction driven by the selector's routed entries (contract C5 v2,
/// C16 v3), with an optional judge stage that scores each parsed candidate
/// (C17). The selector routes the whole record (the source's spans); its
/// entries are taken one at a time, in send order: one Tiny call renders,
/// generates and parses one template on the entry's span.
///
/// Every stored candidate carries two confidences, on its payload and on its
/// `FactCandidate`: `confidence`, the judge's confidence when a judge is
/// configured and the parser's fixed 0.5 otherwise, and `finderConfidence`, the
/// confidence of the entry that routed its span to its template. Nothing
/// here drops a candidate for its confidence; the estate's floor does that when
/// the source is staged (`FactConfidenceFloor`).
///
/// The prompt is text first, so entries on one span share the prefix
/// `<|input|>\n### Text:\n{span}\n\n### Template:\n`. A runtime that keeps its
/// key/value state (the Core AI Tiny engine) continues from it while
/// consecutive entries read the same span.
public struct SelectedTinyFactExtractor: FactExtractor, ShapedFactExtractor {
    public let spec: FactExtractorModelSpec
    public let executionIdentity: String?
    public let library: FactTemplateLibrary
    /// The judge stage, or nil when it is off: the local judge (the estate's
    /// `fact_extraction.judge` row, or the judge package's `default_switch`),
    /// or the Jev judge wrapping it when the estate turns Jev on
    /// (`replacingJudge(_:)`); nil leaves every candidate at the parser's
    /// confidence 0.5.
    public let judge: (any FactJudge)?
    /// The judge package's `default_cut`, the floor GeniusLocusKit applies
    /// while the estate's `fact_confidence_floor` is unset; nil without a
    /// judge or a declared cut.
    public let defaultConfidenceFloor: Double?
    let selector: any FactTemplateSelector
    let generate: @Sendable (String, FactWorkBudget) async throws -> String
    /// Receives each source request's spans, route, generations, parses and
    /// judge scores, and each model call's seconds; nil reports nothing.
    let observer: (any FactExtractionObserver)?
    /// The stage answers a prefetch holds (`prefetch(_:)`); shared by copies.
    let stages = SelectedStageMemo()
    /// A selected-template extractor. `judge` defaults to none; the caller
    /// folds the judge package's identity into `executionIdentity` and passes
    /// its `default_cut` as `defaultConfidenceFloor` (ignored without a
    /// judge). `observer` defaults to none.
    public init(spec:FactExtractorModelSpec,executionIdentity:String?=nil,library:FactTemplateLibrary,selector:any FactTemplateSelector,
                judge:(any FactJudge)?=nil,defaultConfidenceFloor:Double?=nil,observer:(any FactExtractionObserver)?=nil,
                generate:@escaping @Sendable(String,FactWorkBudget) async throws -> String) {
        self.spec=spec; self.executionIdentity=executionIdentity; self.library=library; self.selector=selector; self.judge=judge
        self.defaultConfidenceFloor = judge == nil ? nil : defaultConfidenceFloor
        self.observer=observer; self.generate=generate
    }
    /// This extractor with `judge` as its judge stage, every other part kept:
    /// the default floor, the identity and the spec (the Jev judge decides
    /// per fact and records itself on each, so turning it on re-extracts
    /// nothing). The host wraps the local judge in `JevFactJudge` through it.
    /// Rust twin: `SelectedTinyFactExtractor::with_judge`.
    public func replacingJudge(_ judge: any FactJudge) -> SelectedTinyFactExtractor {
        SelectedTinyFactExtractor(spec: spec, executionIdentity: executionIdentity, library: library, selector: selector,
                                  judge: judge, defaultConfidenceFloor: defaultConfidenceFloor, observer: observer,
                                  generate: generate)
    }
    /// Runs `requests` stage by stage: each selector pass (one finder member)
    /// over every request, then every routed entry's Tiny generation, then
    /// every stored candidate's judge score, so each model serves the whole
    /// batch before the next model loads (through the runtime manager the
    /// next model's admission unloads the idle previous one once, instead of
    /// once per source). Each answer is kept, keyed by that stage's exact
    /// inputs (the pass and the record's span texts; the prompt and input
    /// budget; the candidate and span), until
    /// `endPrefetch()`; `extractShaped` reads them and calls a model only for
    /// what is missing, so a prefetched request's result is the one it would
    /// have had. A stage that fails for a request stops that request's stage
    /// silently; the request then meets the failure again when it is
    /// extracted. Rust twin: `SelectedTinyFactExtractor::prefetch`.
    public func prefetch(_ requests:[ShapedFactRequest]) async {
        stages.begin()
        // A cancelled batch stops here: the loop it precedes meets the
        // cancellation itself, so nothing is kept for it.
        for stage in (0..<selector.findPasses).map(SelectedStage.find) + [.generate, .judge] {
            for request in requests {
                guard !Task.isCancelled else { return }
                _ = try? await walk(request, stage: stage)
            }
        }
    }
    /// Drops every answer the prefetch kept; later extractions call the
    /// models. The judge lets go of its model (`FactJudge.releaseModel`): the
    /// next batch needs it last, after its finders and Tiny, so its memory is
    /// theirs until then (otherwise admission would unload the Tiny worker,
    /// the least recently used, to load the finders, and relaunch it).
    public func endPrefetch() async {
        stages.end()
        await judge?.releaseModel()
    }
    public var selectsTemplates: Bool { true }
    /// Its library, whose bits are checked and recorded at activation.
    public var templateLibrary: FactTemplateLibrary? { library }
    public func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs:FactShapeCatalog.shapes.map(\.id),languages:[],textOnly:true,maximumInputTokens:6144,
               supportedAssertionKinds:[.asserted],templateAdapterID:"arctic-selected-tiny-v2")]
    }
    public func extract(_ request:FactExtractionRequest) async throws -> FactExtractionResponse {
        let result = try await extractShaped(.init(request:request,sourceRevision:.init(estateID:"",sourceID:request.sourceID,contentDigest:request.sourceDigest,contextRevision:""),shapeIDs:[],workBudget:.init(maximumInputTokens:6144,maximumChunks:256,maximumFacts:request.maximumFacts)))
        guard result.coverage.complete else { throw FactExtractionError.needsSubdivision("selected Tiny source incomplete") }
        return result.response
    }
    /// The shaped result. A candidate found again by a later entry is stored
    /// once, with its first entry's confidences.
    ///
    /// Each routed entry is one Tiny call on its span, in send order. An entry whose
    /// output is not complete JSON, or whose generation fails as a subdivision
    /// request, is refused as `<template>:incomplete_output`
    /// and one whose output is not that template's single key holding a list as
    /// `<template>:wrong_key`; the other entries continue. The source's fact
    /// budget is checked once, over everything the source stored.
    public func extractShaped(_ request:ShapedFactRequest) async throws -> ShapedFactResult {
        try await walk(request, stage: nil)!
    }
}
