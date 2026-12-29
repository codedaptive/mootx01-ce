import Foundation
import Testing
@testable import LatticeLib

@Test func latticeCatalogIsOrderedAndTaskScoped() throws {
    let catalog = try #require(FDC.labelSet(depth: 3, language: "en"))
    #expect(!catalog.labels.isEmpty)
    #expect(catalog.labels.map(\.labelID) == catalog.labels.map(\.labelID).sorted())
    #expect(Set(catalog.labels.map(\.labelID)).count == catalog.labels.count)
    #expect(catalog.labels.allSatisfy { $0.labelID.hasPrefix("fdc:") && !$0.descriptiveText.isEmpty })
    #expect(catalog.latticeDigest.count == 64)
}

@Test func latticeScoreRejectsMalformedOrIncompleteModelOutput() throws {
    let catalog = LatticeLabelCatalog(catalogID: "test-catalog", latticeDigest: String(repeating: "a", count: 64),
        language: "en", depth: 3, labels: [
            .init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
            .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])
        ])
    let request = LatticeScoreRequest(sourceRevision: "source-v1", text: "technology",
        currentCode: "500", catalog: catalog, keep: 2, workBudget: 2)
    let valid = LatticeScoreResult.validate(request: request, packageID: "package",
        providerRecipeID: "fdc-v1", policyProfileID: "qualified-fdc-en", scores: [
            .init(code: "600", rawScore: 0.9, scoreKind: .sigmoid),
            .init(code: "500", rawScore: 0.2, scoreKind: .sigmoid)
        ], coveredLabelIDs: ["fdc:500", "fdc:600"], inputTruncated: false)
    #expect(valid.disposition == .scored)
    #expect(valid.scores.first?.code == "600")
    #expect(LatticeScoreResult.validate(request: request, packageID: "package",
        providerRecipeID: "fdc-v1", policyProfileID: "qualified-fdc-en", scores: [
            .init(code: "999", rawScore: 0.9, scoreKind: .sigmoid)
        ], coveredLabelIDs: ["fdc:999"], inputTruncated: false).disposition == .abstained)
    #expect(LatticeScoreResult.validate(request: request, packageID: "package",
        providerRecipeID: "fdc-v1", policyProfileID: "qualified-fdc-en", scores: [
            .init(code: "600", rawScore: .nan, scoreKind: .sigmoid)
        ], coveredLabelIDs: ["fdc:600"], inputTruncated: false).disposition == .abstained)
    #expect(LatticeScoreResult.validate(request: request, packageID: "package",
        providerRecipeID: "fdc-v1", policyProfileID: "qualified-fdc-en", scores: [
            .init(code: "600", rawScore: 0.9, scoreKind: .sigmoid)
        ], coveredLabelIDs: ["fdc:600"], inputTruncated: true).disposition == .partial)
}
