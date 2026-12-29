import FactExtractionKit
import Foundation
import LocusKit

/// An optional field of the opaque progress checkpoint. Progress without it
/// stays legacy; changing to a shaped host restarts at byte zero.
struct TypedFactCandidate: Codable, Sendable {
    let candidate: GroundedFactCandidate
    let canonicalValue: CanonicalFactValue
    /// Which judge decided the candidate; the stored fact's bit 16. In the
    /// progress checkpoint only when `jev` (key `judgeSource`), so a local
    /// candidate omits the key and an absent key reads `local`.
    let judgeSource: FactJudgeSource

    init(candidate: GroundedFactCandidate, canonicalValue: CanonicalFactValue, judgeSource: FactJudgeSource = .local) {
        self.candidate = candidate; self.canonicalValue = canonicalValue; self.judgeSource = judgeSource
    }

    private enum CodingKeys: String, CodingKey { case candidate, canonicalValue, judgeSource }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        candidate = try container.decode(GroundedFactCandidate.self, forKey: .candidate)
        canonicalValue = try container.decode(CanonicalFactValue.self, forKey: .canonicalValue)
        judgeSource = try container.decodeIfPresent(FactJudgeSource.self, forKey: .judgeSource) ?? .local
    }

    func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(candidate, forKey: .candidate)
        try container.encode(canonicalValue, forKey: .canonicalValue)
        if judgeSource != .local { try container.encode(judgeSource, forKey: .judgeSource) }
    }
}
