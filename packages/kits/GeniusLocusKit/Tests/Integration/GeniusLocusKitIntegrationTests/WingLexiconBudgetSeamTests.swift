import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

/// Twin of Rust `wing_lexicon_budget_seam_tests`.
@Suite("Wing lexicon budget seam")
struct WingLexiconBudgetSeamTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_100)

    private struct Env {
        let kit: GeniusLocusKit
        let handle: EstateHandle
    }

    private func env() async throws -> Env {
        let owner = OwnerCredentials(ownerIdentifier: "wing-budget-seam")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        return Env(kit: kit, handle: handle)
    }

    private func file(_ env: Env, wing: String, count: Int) async throws -> [String] {
        let frames = (0..<count).map { index in
            CaptureFrame(content: "\(wing) note \(index) about the harbour ferry and tide", channel: .typed,
                room: "notes", latticeAnchor: .udc("100"), addedBy: "wing-budget-seam",
                embeddingModelID: "deterministic", wing: wing)
        }
        let drawers = try await env.kit.captureBatch(env.handle, frames, now: now)
        return drawers.map(\.id)
    }

    private func wingID(_ env: Env, _ name: String) async throws -> String {
        let estate = try await env.kit.estate(for: env.handle)
        let root = try #require(try await estate.nodeStore.rootNode())
        let wing = try #require(try await estate.nodeStore.childNodes(parentId: root.id).first { $0.displayName == name })
        return wing.id.uuidString.lowercased()
    }

    @Test func loweredBudgetIsSharedByTailCensusDrainAndReads() async throws {
        let env = try await env()
        await env.kit.setWingLexiconBudgetForTests(8)
        let overIDs = try await file(env, wing: "over", count: 10)
        let fitsIDs = try await file(env, wing: "fits", count: 8)
        let over = try await wingID(env, "over")
        let fits = try await wingID(env, "fits")

        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: overIDs + fitsIDs,
            lanes: ["lexicon"], now: now)
        #expect(report.owedSignals.contains(.init(scopeID: over, lane: "lexicon", reason: "budgetExceeded")))
        #expect(report.lexiconWings == [fits])
        #expect(!report.completed)
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 1)
        _ = try await env.kit.enqueueDuty(.wingLexicon, in: env.handle, now: now)
        let drained = try await env.kit.drainDuty(.wingLexicon, in: env.handle, now: now)
        #expect(drained.unitsPaid == 0)
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 1)

        let overRead = try await env.kit.queryWingLexicon(env.handle, wingID: over, term: "note")
        #expect(overRead.readReceipt.availability == "missing")
        #expect(overRead.readReceipt.coverage.eligible == 9)
        let fitsRead = try await env.kit.queryWingLexicon(env.handle, wingID: fits, term: "note")
        #expect(fitsRead.readReceipt.availability == "available")
    }

    @Test func loweredBudgetCapsTheLexiconSignalReadCohort() async throws {
        let env = try await env()
        await env.kit.setWingLexiconBudgetForTests(8)
        let ids = try await file(env, wing: "over", count: 10)
        let wing = try await wingID(env, "over")
        // Exclude the tenth id: it is outside the nine-source capped cohort,
        // but a read using the default limit would include it and be blocked.
        let admitted = Set(ids.sorted().prefix(9))
        let request = SignalReadRequest(query: "note",
            signal: SignalSelector(kind: .lexicon, model: "ppmi", scope: .wing(wing)),
            mode: "only", filter: .idIn(admitted))
        let read = try await env.kit.querySignal(env.handle, request)
        #expect(read.readReceipt.reason != "scope_not_fully_authorized")
        #expect(read.readReceipt.availability == "missing")
    }

    @Test func defaultBudgetBuildsNineSourcesInline() async throws {
        let env = try await env()
        let ids = try await file(env, wing: "over", count: 9)
        let wing = try await wingID(env, "over")
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids,
            lanes: ["lexicon"], now: now)
        #expect(report.lexiconWings.contains(wing))
    }
}
