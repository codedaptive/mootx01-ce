import Foundation

public protocol FactQualifier: Sendable {
    var executionIdentity: String? { get }
    var packageID: String { get }
    var providerRecipeID: String { get }
    var taskRecipeID: String { get }
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult
}
