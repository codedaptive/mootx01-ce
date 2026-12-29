import FactExtractionKit
import Foundation

/// A test-set or reference-vector claim, the JSON string
/// `{"fields": {...}, "template": "..."}`, as the judge's candidate. Shared by
/// the `FactExtractionKitIntegrationTests` and `FactExtractionKitValidationTests`
/// targets.
public enum JudgeClaim {
    public static func candidate(_ claim: String) throws -> FactJudgeCandidate {
        struct Claim: Decodable { let template: String; let fields: [String: String] }
        let decoded = try JSONDecoder().decode(Claim.self, from: Data(claim.utf8))
        return FactJudgeCandidate(template: decoded.template, variant: nil, fields: decoded.fields)
    }
}
