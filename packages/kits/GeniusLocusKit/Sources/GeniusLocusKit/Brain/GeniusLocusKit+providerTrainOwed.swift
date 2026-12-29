import CorpusKit

extension GeniusLocusKit {
    func providerTrainOwed(for handle: EstateHandle) async throws -> Bool {
        guard registry[handle] != nil, let corpus = corpusKits[handle] else { return false }
        return try await corpus.providerTrainOwed()
    }
}
