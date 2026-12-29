import FactExtractionKit

extension SelectedTinyFactExtractor {
    /// The rejected-reason suffix of a candidate the Jev judge put below its
    /// group's cut: `<template>:below_jev_cut`. Rust twin: `BELOW_JEV_CUT_REASON`.
    public static let belowJevCutReason = "below_jev_cut"
    /// The judge's verdict on one payload from a source with access posture
    /// `source`. A judge error other than `unavailable`, and a confidence, a
    /// probability or a cut that is not finite or lies outside [0, 1], fails
    /// the source as `inferenceFailed`; it is never a subdivision request.
    /// `unavailable` (the runtime refused the judge for now) and cancellation
    /// propagate.
    static func judgment(judge:any FactJudge,payload:FactTemplatePayload,spanText:String,source:FactSourceAccess) async throws -> FactJudgment {
        let verdict:FactJudgment
        do {
            verdict=try await judge.judge(FactJudgeCandidate(template:payload.template,variant:payload.variant,fields:payload.fields),
                                          spanText:spanText,source:source)
        } catch is CancellationError {
            throw CancellationError()
        } catch FactExtractionError.inferenceFailed(let reason) {
            throw FactExtractionError.inferenceFailed("judge: "+reason)
        } catch FactExtractionError.unavailable(let reason) {
            // The judge's runtime could not run it now (no memory, a deadline):
            // the source waits and is tried again, as for a finder member.
            throw FactExtractionError.unavailable("judge: "+reason)
        } catch {
            throw FactExtractionError.inferenceFailed("judge: \(error)")
        }
        let values:[Double]
        switch verdict {
        case .local(let confidence): values=[confidence]
        case .jev(let pTrue, let cut): values=[pTrue, cut]
        case .unjudged: values=[]
        }
        guard values.allSatisfy({ $0.isFinite && (0...1).contains($0) }) else {
            throw FactExtractionError.inferenceFailed("judge: confidence is not a finite value in [0, 1]")
        }
        return verdict
    }
    /// `item` with `confidence` on its candidate and both confidences on its
    /// payload, recording `judgeSource`.
    static func scored(_ item:ShapedFactCandidate,confidence:Double,finderConfidence:Double,judgeSource:FactJudgeSource) -> ShapedFactCandidate {
        let c=item.candidate, v=item.canonicalValue
        return ShapedFactCandidate(
            candidate:FactCandidate(subject:c.subject,predicate:c.predicate,object:c.object,evidenceQuote:c.evidenceQuote,confidence:confidence,
                                    assertionKind:c.assertionKind,searchAliases:c.searchAliases,sourceAttributionProof:c.sourceAttributionProof),
            canonicalValue:CanonicalFactValue(catalogID:v.catalogID,catalogDigest:v.catalogDigest,shapeID:v.shapeID,predicateID:v.predicateID,
                                              valueType:v.valueType,normalizedValue:v.normalizedValue,temporalPrecision:v.temporalPrecision,
                                              assertionKind:v.assertionKind,polarity:v.polarity,modality:v.modality,attribution:v.attribution,
                                              payloadVersion:v.payloadVersion,sourceAttributionProof:v.sourceAttributionProof,
                                              templatePayload:v.templatePayload?.scored(confidence:confidence,finderConfidence:finderConfidence)),
            judgeSource:judgeSource)
    }
}
