// ScoredAnchorTests.swift
//
// Tests for EideticLib.scoredAnchor(anchor:suggestion:): the view never
// alters the anchor, and `agreement` is nil when there is no scored
// suggestion.

import Testing
@testable import EideticLib
import LatticeLib

@Test func scoredAnchorIsPureAndUnscoredIsNotDisagreement() {
    let anchor = Anchor(code: "500", wikidataQID: nil, confidence: 32, dataVersion: "1")
    let empty = EideticLib.scoredAnchor(anchor: anchor, suggestion: nil)
    #expect(empty.anchor == anchor)
    #expect(empty.agreement == nil)
    #expect(empty.suggestedCode == nil)
    let catalog = LatticeLabelCatalog(catalogID: "catalog", latticeDigest: String(repeating: "a", count: 64),
        language: "en", depth: 1, labels: [
            .init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
            .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
    let request = LatticeScoreRequest(sourceRevision: "revision", text: "text",
        currentCode: "500", catalog: catalog, keep: 2, workBudget: 2)
    let suggestion = LatticeScoreResult.validate(request: request, packageID: "package",
        providerRecipeID: "filing", policyProfileID: "qualified-filing", scores: [
            .init(code: "600", rawScore: 0.9, scoreKind: .sigmoid),
            .init(code: "500", rawScore: 0.2, scoreKind: .sigmoid)],
        coveredLabelIDs: ["fdc:500", "fdc:600"], inputTruncated: false)
    let projected = EideticLib.scoredAnchor(anchor: anchor, suggestion: suggestion)
    #expect(projected.anchor == anchor)
    #expect(projected.agreement == false)
    #expect(projected.suggestedCode == "600")
}

@Test func scoredAnchorAgreementIsTrueWhenCodesMatch() {
    let anchor = Anchor(code: "500", wikidataQID: "Q2329", confidence: 32, dataVersion: "fixture")
    let suggestion = LatticeScoreResult(
        sourceRevision: "revision", packageID: "package", providerRecipeID: "filing",
        catalogID: "catalog", policyProfileID: "policy",
        scores: [.init(code: "500", rawScore: 0.9, scoreKind: .sigmoid)],
        coverage: .init(requestedLabels: 1, coveredLabelIDs: ["fdc:500"], inputTruncated: false),
        disposition: .scored)
    let projected = EideticLib.scoredAnchor(anchor: anchor, suggestion: suggestion)
    #expect(projected.agreement == true)
    #expect(projected.suggestedCode == "500")
    #expect(projected.anchor == anchor)
    #expect(projected.disposition == .scored)
    #expect(projected.suggestion == suggestion)
}

@Test func nonScoredDispositionsCarryNoSuggestedCode() {
    let anchor = Anchor(code: "500", wikidataQID: "Q2329", confidence: 32, dataVersion: "fixture")
    let dispositions: [LatticeScoreDisposition] = [.abstained, .partial, .unsupported]
    for disposition in dispositions {
        let suggestion = LatticeScoreResult(
            sourceRevision: "revision", packageID: "package", providerRecipeID: "filing",
            catalogID: "catalog", policyProfileID: "policy",
            scores: [.init(code: "500", rawScore: 0.9, scoreKind: .sigmoid)],
            coverage: .init(requestedLabels: 1, coveredLabelIDs: ["fdc:500"], inputTruncated: false),
            disposition: disposition)
        let projected = EideticLib.scoredAnchor(anchor: anchor, suggestion: suggestion)
        #expect(projected.suggestedCode == nil)
        #expect(projected.agreement == nil)
        #expect(projected.disposition == disposition)
        #expect(projected.suggestion == suggestion)
        #expect(projected.anchor == anchor)
    }
}
