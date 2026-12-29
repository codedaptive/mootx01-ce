import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("attachedCorpus")
struct AttachedCorpusTests {
    private static let now = Date(timeIntervalSince1970: 1_750_000_001)

    @Test func usesAttachedWholeContentMode() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "attached-mode")
        let engine = try await attachedCorpus(kit, handle)
        #expect(engine.engineMode.mode == .attached)
        #expect(engine.engineMode.indexUnit == .wholeContent)
    }

    @Test func indexesCapturedDrawerByID() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "attached-drawer")
        let drawer = try await captureDrawer(kit, handle, tag: "indexed")
        let engine = try await attachedCorpus(kit, handle, models: [.deterministic])
        #expect(try await engine.indexContent(id: drawer.id, now: Self.now))
        #expect(try await engine.indexedContentIDs().contains(drawer.id))
    }

    @Test func missingDrawerIsNotIndexed() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "attached-missing")
        let engine = try await attachedCorpus(kit, handle, models: [.deterministic])
        #expect(try await !engine.indexContent(id: "not-a-drawer", now: Self.now))
        #expect(try await !engine.indexedContentIDs().contains("not-a-drawer"))
    }

    @Test func defaultStoragePersistsAndFreshOverrideIsEmpty() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "attached-storage")
        let drawer = try await captureDrawer(kit, handle, tag: "persisted")
        let engine = try await attachedCorpus(kit, handle)
        #expect(try await engine.indexContent(id: drawer.id, now: Self.now))

        let reopened = try await attachedCorpus(kit, handle)
        #expect(try await reopened.indexedContentIDs().contains(drawer.id))

        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let isolated = try await attachedCorpus(kit, handle, storage: storage)
        #expect(try await isolated.indexedContentIDs().isEmpty)
    }

    @Test func overrideStorageStillIndexesEstateDrawers() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "attached-override")
        let drawer = try await captureDrawer(kit, handle, tag: "override")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let engine = try await attachedCorpus(kit, handle, models: [.deterministic], storage: storage)
        #expect(try await engine.indexContent(id: drawer.id, now: Self.now))
        #expect(try await engine.indexedContentIDs().contains(drawer.id))

        let defaultEngine = try await attachedCorpus(kit, handle, models: [.deterministic])
        #expect(try await !defaultEngine.indexedContentIDs().contains(drawer.id))
    }
}
