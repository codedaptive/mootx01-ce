import CorpusKit
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

// In-memory storage: these are unit tests, with no real database.
@Suite
struct CorpusContentEngineModeTests {
    private func makeAttached() async throws -> CorpusContentEngine {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateAttachedProfile(storage)
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        return try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: EmptyContentSource(),
            models: [.deterministic])
    }

    private func makeStandalone() async throws -> CorpusContentEngine {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        return try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
    }

    private func readMode(_ engine: CorpusContentEngine) -> CorpusContentEngineMode {
        engine.engineMode
    }

    @Test func attachedEngineReportsAttachedWholeContent() async throws {
        let engine = try await makeAttached()
        let mode = readMode(engine)
        #expect(mode.mode == .attached)
        #expect(mode.indexUnit == .wholeContent)
    }

    @Test func standaloneEngineReportsStandaloneWholeContent() async throws {
        let engine = try await makeStandalone()
        let mode = readMode(engine)
        #expect(mode.mode == .standalone)
        #expect(mode.indexUnit == .wholeContent)
    }

    @Test func attachedAndStandaloneModesDiffer() async throws {
        let attached = try await makeAttached()
        let standalone = try await makeStandalone()
        #expect(readMode(attached) != readMode(standalone))
    }
}

private struct EmptyContentSource: CorpusContentSource {
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { nil }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    func activeContentIDs() async throws -> [CorpusContentID] { [] }
}
