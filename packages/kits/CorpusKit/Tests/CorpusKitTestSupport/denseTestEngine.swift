// A whole-content Corpus engine on in-memory storage over DenseTestSource, embedding with
// a DenseRecordingProvider, for the dense-text suites.
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory

public func denseTestEngine(
    _ records: [CorpusContentRecord], provider: DenseRecordingProvider
) async throws -> CorpusContentEngine {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    return try await CorpusContentEngine(
        storage: storage,
        configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
        source: DenseTestSource(records), models: [.randomIndexing(provider: provider)])
}
