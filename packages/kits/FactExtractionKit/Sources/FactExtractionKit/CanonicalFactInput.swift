import Foundation

public struct CanonicalFactInput: Sendable, Equatable {
    public let candidate: FactCandidate
    public let polarity: CanonicalFactPolarity
    public let modality: CanonicalFactModality
    public let attribution: String?

    public init(candidate: FactCandidate, polarity: CanonicalFactPolarity = .positive,
                modality: CanonicalFactModality? = nil, attribution: String? = nil) {
        self.candidate = candidate
        self.polarity = polarity
        self.modality = modality ?? (candidate.assertionKind == .hypothesized ? .hypothetical : .factual)
        self.attribution = attribution.map(CanonicalFactNormalizer.normalizedText)
    }
}
