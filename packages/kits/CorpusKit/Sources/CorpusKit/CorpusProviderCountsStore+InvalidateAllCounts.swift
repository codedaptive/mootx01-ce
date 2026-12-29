import PersistenceKit

extension CorpusProviderCountsStore {
    package static func invalidateAllCounts(in rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(table: "corpus_provider_vocab", where: .isTrue)
        _ = try await rowStore.update(
            table: "corpus_provider_counts", values: ["counts": .blob(invalidatedCountsSentinel)], where: .isTrue)
    }
}
