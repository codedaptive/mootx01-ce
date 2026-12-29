import Foundation

public struct ShapedFactCandidate: Codable, Equatable, Sendable {
    public let candidate: FactCandidate
    public let canonicalValue: CanonicalFactValue
    /// Which judge decided the candidate (`local` when no judge did). The
    /// host records it on the stored fact (KGFact operational bit 16). Encoded
    /// as `judgeSource` only when it is `jev`, so a local candidate carries no
    /// such key and an absent key decodes as `local`. Rust twin:
    /// `ShapedFactCandidate::judge_source`.
    public let judgeSource: FactJudgeSource

    public init(candidate: FactCandidate, canonicalValue: CanonicalFactValue, judgeSource: FactJudgeSource = .local) {
        self.candidate = candidate
        self.canonicalValue = canonicalValue
        self.judgeSource = judgeSource
    }

    private enum CodingKeys: String, CodingKey { case candidate, canonicalValue, judgeSource }

    public init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        candidate = try container.decode(FactCandidate.self, forKey: .candidate)
        canonicalValue = try container.decode(CanonicalFactValue.self, forKey: .canonicalValue)
        judgeSource = try container.decodeIfPresent(FactJudgeSource.self, forKey: .judgeSource) ?? .local
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(candidate, forKey: .candidate)
        try container.encode(canonicalValue, forKey: .canonicalValue)
        if judgeSource != .local { try container.encode(judgeSource, forKey: .judgeSource) }
    }
}
