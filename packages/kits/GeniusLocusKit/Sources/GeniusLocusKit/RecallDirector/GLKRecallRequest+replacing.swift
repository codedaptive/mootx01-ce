import CorpusKit
import LocusKit

extension GLKRecallRequest {
    /// This request with `limit` replaced and every other field kept. The
    /// director uses it to widen the lanes' presentation cut to the
    /// cross-encoder pool; the caller's own limit is re-applied after the
    /// stage.
    func replacing(limit: Int) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: frame, mode: mode, scoring: scoring, limit: limit, fallback: fallback,
            queryText: queryText, traceLimit: traceLimit, origin: origin,
            recallShape: recallShape, door: door, composition: composition,
            frontierK: frontierK, anomalousFilter: anomalousFilter,
            subSpanScoring: subSpanScoring, rerankDirective: rerankDirective,
            chestDiversity: chestDiversity)
    }

    /// This request with `rerankDirective` replaced and every other field kept.
    /// The recall router uses it to apply a route's transform without altering
    /// any other caller-specified parameter.
    func replacing(rerankDirective: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: frame, mode: mode, scoring: scoring, limit: limit, fallback: fallback,
            queryText: queryText, traceLimit: traceLimit, origin: origin,
            recallShape: recallShape, door: door, composition: composition,
            frontierK: frontierK, anomalousFilter: anomalousFilter,
            subSpanScoring: subSpanScoring, rerankDirective: rerankDirective,
            chestDiversity: chestDiversity)
    }
}
