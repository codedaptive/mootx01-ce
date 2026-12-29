// LatticeScoring.swift
//
// The lattice scorer contract. The request, result and label-catalog
// types it names each have their own file beside this one.

public protocol LatticeScorer: Sendable {
    var packageID: String { get }
    var providerRecipeID: String { get }
    var policyProfileID: String { get }
    var supportedLanguages: Set<String> { get }
    var labelLimit: Int { get }
    var inputLimit: Int { get }
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult
}
