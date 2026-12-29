import Foundation

public struct FactQualificationPolicy: Sendable, Equatable {
    public let mode: FactQualificationMode
    public let profileID: String
    public let qualifiedForFiltering: Bool
    public let languages: [String]
    public let positiveThreshold: Double
    public let negativeThreshold: Double

    public init(mode: FactQualificationMode = .shadow, profileID: String,
                qualifiedForFiltering: Bool = false, languages: [String],
                positiveThreshold: Double, negativeThreshold: Double) {
        self.mode = mode; self.profileID = profileID
        self.qualifiedForFiltering = qualifiedForFiltering; self.languages = languages
        self.positiveThreshold = positiveThreshold; self.negativeThreshold = negativeThreshold
    }
}
