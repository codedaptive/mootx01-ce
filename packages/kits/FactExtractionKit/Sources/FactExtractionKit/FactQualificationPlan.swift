import Foundation

public struct FactQualificationPlan: Sendable, Equatable {
    public let disposition: FactQualificationDisposition
    public let extractionRequest: ShapedFactRequest?
    public let coverageComplete: Bool
    public let qualificationResult: FactQualificationResult?
    public let policyProfileID: String
    public let reason: String?
}
