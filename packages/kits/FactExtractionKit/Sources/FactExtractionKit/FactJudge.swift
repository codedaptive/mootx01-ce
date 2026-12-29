import Foundation

/// The last stage of the selector → Tiny → judge chain (contract 2.0.0 C17).
/// The on-device judge is a spam filter that scores and never decides: it
/// returns its confidence that the candidate is a true fact, and that
/// confidence becomes the stored fact's confidence. Whether such a fact is
/// kept is the estate's confidence floor (`FactConfidenceFloor`) and, after
/// storage, the user's review of the provisional fact. The Jev judge decides
/// against its group's cut (`FactJudgment.jev`). The span text the candidate
/// came from, and its source's access posture, are passed alongside it.
/// Rust twin: `fact_extraction_kit::FactJudge`.
public protocol FactJudge: Sendable {
    /// The judge's verdict on `candidate` from `spanText`, whose source has
    /// the access posture `source`. An on-device judge returns `.local`; a
    /// judge that sends text off the device checks `source` before it builds
    /// anything to send.
    ///
    /// - Throws: any error; `SelectedTinyFactExtractor` fails the source with
    ///   `FactExtractionError.inferenceFailed`, except `unavailable` (the
    ///   judge cannot run now), which it passes on so the source waits. A
    ///   returned confidence or probability that is not finite or lies
    ///   outside [0, 1] fails the source as `inferenceFailed`.
    func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment
    /// Lets go of the judge's model while it is not needed (the judge loads it
    /// again on its next call). `SelectedTinyFactExtractor.endPrefetch()`
    /// calls it once a batch is done, because the next batch needs the judge
    /// last of its three models.
    func releaseModel() async
}
