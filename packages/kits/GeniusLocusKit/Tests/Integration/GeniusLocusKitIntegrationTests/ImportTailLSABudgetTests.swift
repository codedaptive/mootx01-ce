import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

/// Twin of Rust `import_tail_lsa_budget_tests`.
/// Four sources cross both budgets through their test seams: the rebuild runs
/// under `ScopedLSAIndex.$maxCellsForTests` at 2 cells (below any 4-document
/// matrix), and the coordinator's wing-lexicon budget is lowered to 3 sources,
/// the smallest `setWingLexiconBudgetForTests` takes.
@Suite("Import tail LSA budget")
struct ImportTailLSABudgetTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_100)

    private struct Env {
        let kit: GeniusLocusKit
        let handle: EstateHandle
    }

    private func env() async throws -> Env {
        let owner = OwnerCredentials(ownerIdentifier: "import-tail-lsa-budget")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        return Env(kit: kit, handle: handle)
    }

    private func file(_ env: Env, texts: [String]) async throws -> [String] {
        let frames = texts.map { CaptureFrame(content: $0, channel: .typed, room: "ledger", latticeAnchor: .udc("100"),
            addedBy: "import-tail-lsa-budget", embeddingModelID: "deterministic", wing: "archive") }
        let drawers = try await env.kit.captureBatch(env.handle, frames, now: now)
        return drawers.map(\.id)
    }

    private func wingID(_ env: Env) async throws -> String {
        let estate = try await env.kit.estate(for: env.handle)
        let root = try #require(try await estate.nodeStore.rootNode())
        let wing = try #require(try await estate.nodeStore.childNodes(parentId: root.id).first { $0.displayName == "archive" })
        return wing.id.uuidString.lowercased()
    }

    @Test func importTailReportsAnOverBudgetLSAWingOwedAndSucceeds() async throws {
        let env = try await env()
        await env.kit.setWingLexiconBudgetForTests(3)
        let ids = try await file(env, texts: (0..<4).map { "ledger entry term\($0) filed" })
        let report = try await ScopedLSAIndex.$maxCellsForTests.withValue(2) {
            try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, now: now)
        }
        let wing = try await wingID(env)
        #expect(!report.completed)
        #expect(report.touchedWings == [wing])
        #expect(report.lexiconWings.isEmpty)
        #expect(report.rebuiltWings.isEmpty)
        #expect(report.owedSignals.contains(.init(scopeID: wing, lane: "lsa", reason: "full_vocabulary_matrix_budget")))
        #expect(report.owedSignals.contains(.init(scopeID: wing, lane: "lexicon", reason: "budgetExceeded")))
    }
}
