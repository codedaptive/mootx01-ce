import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing

/// A real wing build on in-memory storage, with the matrix budget lowered through
/// `ScopedLSAIndex.$maxCellsForTests`. The cohort has 3 documents and 4 distinct
/// keyword tokens (alpha, beta, gamma, delta): a 12-cell matrix.
@Suite("Scoped LSA matrix budget seam")
struct ScopedLSAMatrixBudgetSeamTests {
    private let wingID = "6b1d3c52-0f4e-4a8b-9c7d-2e5f8a1b3c4d"
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let cohort = [
        ScopedLSADocument(id: "doc-a", revision: 1, digest: "digest-a", text: "alpha beta gamma"),
        ScopedLSADocument(id: "doc-b", revision: 1, digest: "digest-b", text: "beta gamma delta"),
        ScopedLSADocument(id: "doc-c", revision: 1, digest: "digest-c", text: "alpha delta"),
    ]

    private func build(budget: Int) async throws -> ScopedBuildReport {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: CorpusProviderCoverageStore.schemaDeclaration)
        let index = ScopedLSAIndex(storage: storage, vectorStore: VectorStore(storage: storage))
        let request = ScopedBuildRequest(wingID: wingID, membershipRevision: "wing-rev-1",
                                         maxDocuments: 100, now: now)
        let cohort = cohort
        let report = try await ScopedLSAIndex.$maxCellsForTests.withValue(budget) {
            try await index.buildWingLSA(request, cohort: cohort, stillCurrent: { true })
        }
        await storage.close()
        return report
    }

    @Test("a budget one cell under the 12-cell matrix refuses the build")
    func buildRefusedWhenTheMatrixExceedsTheScopedBudget() async throws {
        let report = try await build(budget: 11)
        #expect(report.completed == false)
        #expect(report.reason == "full_vocabulary_matrix_budget")
        #expect(report.covered == 0)
    }

    @Test("a budget of exactly the 12-cell matrix lets the build complete")
    func buildCompletesWhenTheMatrixMeetsTheScopedBudget() async throws {
        let report = try await build(budget: 12)
        #expect(report.reason != "full_vocabulary_matrix_budget")
        #expect(report.completed == true, "reason \(report.reason ?? "nil")")
    }
}
