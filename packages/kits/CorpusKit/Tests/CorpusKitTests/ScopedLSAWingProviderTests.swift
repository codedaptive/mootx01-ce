import Testing
@testable import CorpusKitProviders

@Suite("Scoped LSA wing provider")
struct ScopedLSAWingProviderTests {
    /// CORPUSKIT_SPEC scoped LSA full vocabulary: the wing provider retains rare query terms beyond the default cap.
    @Test func wingProviderKeepsSingletonTermsBeyondLegacyColumns() async throws {
        let common = (0..<600).map { "common\($0)" }.joined(separator: " ")
        let documents = ["birthday march12th jordan", "orchard apples planting", "compiler memory crash"]
            .enumerated().map { index, rare in
                ScopedLSADocument(id: "rare-\(index)", revision: 1, digest: "rare-digest-\(index)",
                                  text: "\(common) \(rare)")
            }.sorted { $0.id < $1.id }
        let (provider, vocabularySize) = ScopedLSAIndex.wingProvider(
            modelID: try ScopedLSAIndex.modelID(wingID: "00000000-0000-4000-8000-000000000001"),
            documents: documents)
        #expect(vocabularySize == 609)
        for document in documents {
            provider.train(document: document.text)
        }
        provider.finalize()

        var queryVector: [Float] = []
        var embeddingError: String?
        do {
            queryVector = try await provider.embedFloat("birthday march12th jordan")
        } catch {
            embeddingError = String(describing: error)
        }
        #expect(embeddingError == nil)
        #expect(!queryVector.isEmpty)
        let bestIndex = (0..<3).compactMap { index -> (index: Int, score: Float)? in
            guard let embedding = provider.documentEmbedding(at: index) else { return nil }
            return (index, zip(queryVector, embedding).reduce(Float(0)) { $0 + $1.0 * $1.1 })
        }.max { $0.score < $1.score }?.index
        #expect(bestIndex == 0)
    }
}
