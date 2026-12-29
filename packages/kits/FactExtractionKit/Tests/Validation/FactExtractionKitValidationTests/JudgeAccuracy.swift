import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation

/// A package's accuracy on the test set at its own cut: every row judged, and
/// kept only when `FactConfidenceFloor.apply` keeps a candidate carrying the
/// row's score.
struct JudgeAccuracy {
    /// `package.defaults.cut` through `FactConfidenceFloor.validated`.
    let cut: Double
    /// Kept rows of kind `true`.
    let truePassed: Int
    /// Kept rows of any other kind.
    let falsePassed: Int

    /// - Throws: `JudgeValidationFailure` when the package declares no cut, or
    ///   naming the row whose judgment threw or was not local.
    init(_ package: FactJudgePackage, rows: [JudgeTestSet.Row], name: String) async throws {
        guard let declared = package.defaults.cut else {
            throw JudgeValidationFailure("\(name): judge manifest declares no default_cut")
        }
        let cut = try FactConfidenceFloor.validated(declared)
        var truePassed = 0, falsePassed = 0
        for row in rows {
            let judgment: FactJudgment
            do {
                judgment = try await package.judge.judge(JudgeClaim.candidate(row.claim), spanText: row.text, source: .localOnly)
            } catch {
                throw JudgeValidationFailure("\(name): row \(row.rowID): \(error)")
            }
            guard case .local(let score) = judgment else {
                throw JudgeValidationFailure("\(name): row \(row.rowID): judgment \(judgment) is not local")
            }
            guard Self.kept(score, cut: cut, rowID: row.rowID) else { continue }
            if row.kind == "true" { truePassed += 1 } else { falsePassed += 1 }
        }
        self.cut = cut
        self.truePassed = truePassed
        self.falsePassed = falsePassed
    }

    /// Whether the floor keeps a candidate of confidence `score` at `cut`.
    private static func kept(_ score: Double, cut: Double, rowID: String) -> Bool {
        let candidate = FactCandidate(subject: rowID, predicate: "", object: "", evidenceQuote: "", confidence: score)
        let response = FactExtractionResponse(sourceDigest: rowID, providerID: "judge-validation", modelID: "",
                                              modelVersion: "", schemaVersion: "", candidates: [candidate])
        return FactConfidenceFloor.apply(cut, to: response).response.candidates.contains(candidate)
    }
}
