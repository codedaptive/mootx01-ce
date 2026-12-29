import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

private struct P04WingFixture: Decodable {
    struct Source: Decodable {
        let key: String
        let id: String
        let text: String
        let sensitivity: String
        let eligible: Bool
    }
    struct Wing: Decodable {
        let key: String
        let id: String
        let sources: [Source]
    }
    struct Edit: Decodable { let sourceKey: String; let replacementText: String }
    let query: String
    let wings: [Wing]
    let edit: Edit

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Fixtures/adr032033/P04-wing-lsa.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

private struct P04Capture {
    let source: P04WingFixture.Source
    let drawer: Drawer
}

private struct P04Environment {
    let fixture: P04WingFixture
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let owner: OwnerCredentials
    let locus: LocusKit.Estate
    let corpus: CorpusContentEngine
    let estateStorage: InMemoryStorage
    let captures: [String: P04Capture]
    let wingIDs: [String: String]
    let now: Date
}

private func p04Sensitivity(_ value: String) -> AdjectiveSensitivity {
    switch value {
    case "elevated": .elevated
    case "restricted": .restricted
    case "secret": .secret
    default: .normal
    }
}

private func p04Environment() async throws -> P04Environment {
    let fixture = try P04WingFixture.load()
    let now = Date(timeIntervalSince1970: 1_800_000_000)
    let owner = OwnerCredentials(ownerIdentifier: "p04-wing-lsa-tests")
    let locusStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: locusStorage, owner: owner, now: now)
    let kit = GeniusLocusKit()
    let handle = try await kit.open(storage: locusStorage, owner: owner, now: now)
    let locus = try await LocusKit.Estate.open(storage: locusStorage, owner: owner, now: now)
    let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: LsaProvider(rank: 4, svdSweeps: 12))])
    try await kit.registerCorpus(corpus, for: handle)

    var captures: [String: P04Capture] = [:]
    for wing in fixture.wings {
        for source in wing.sources {
            let captured = try await kit.capture(handle, CaptureFrame(
                content: source.text, channel: .typed, room: "p04-wing-lsa",
                latticeAnchor: .udc("000"), addedBy: "p04-tests",
                embeddingModelID: "lsa-v1", sensitivity: p04Sensitivity(source.sensitivity),
                lineageID: UUID(uuidString: source.id), wing: wing.key), now: now.addingTimeInterval(TimeInterval(captures.count)))
            try await corpus.indexContent(id: captured.id, now: now)
            captures[source.key] = P04Capture(source: source, drawer: captured)
        }
    }
    let root = try #require(try await locus.nodeStore.rootNode())
    let wingNodes = try await locus.nodeStore.childNodes(parentId: root.id)
    let wingIDs = Dictionary(uniqueKeysWithValues: fixture.wings.compactMap { wing in
        wingNodes.first(where: { $0.lookupName == wing.key.lowercased() })
            .map { (wing.key, $0.id.uuidString.lowercased()) }
    })
    return P04Environment(fixture: fixture, kit: kit, handle: handle, owner: owner,
        locus: locus, corpus: corpus, estateStorage: locusStorage, captures: captures,
        wingIDs: wingIDs, now: now)
}

private actor P04PrePublishGate {
    private var checks = 0
    private var reachedThird = false
    private var thirdWaiter: CheckedContinuation<Void, Never>?
    private var releaseWaiter: CheckedContinuation<Void, Never>?

    func check() async -> Bool {
        checks += 1
        guard checks == 3 else { return true }
        reachedThird = true
        thirdWaiter?.resume()
        thirdWaiter = nil
        await withCheckedContinuation { releaseWaiter = $0 }
        return true
    }

    func waitForThirdCheck() async {
        if reachedThird { return }
        await withCheckedContinuation { thirdWaiter = $0 }
    }

    func release() {
        releaseWaiter?.resume()
        releaseWaiter = nil
    }
}

@Suite("P04 wing-scoped LSA source recall", .serialized)
struct P04WingLSARecallTests {
    @Test("Q03 retrieves real evidence from one or several independent wing bases")
    func q03UsesDistinctWingBasesAndFusesRanks() async throws {
        let env = try await p04Environment()
        let engineering = try #require(env.wingIDs["engineering"])
        let operations = try #require(env.wingIDs["operations"])
        let engineeringBuild = try await env.kit.rebuildWingLSA(env.handle, wingID: engineering, now: env.now)
        let operationsBuild = try await env.kit.rebuildWingLSA(env.handle, wingID: operations, now: env.now)
        #expect(engineeringBuild.completed && engineeringBuild.requested == 2 && engineeringBuild.covered == 2,
                "restricted and secret sources are outside the Engineering cohort")
        #expect(operationsBuild.completed && operationsBuild.requested == 2 && operationsBuild.covered == 2,
                "restricted and secret sources are outside the Operations cohort")

        let single = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering], limit: 4)
        let operationsSingle = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [operations], limit: 4)
        #expect(single.readReceipt.scope == .wing(engineering))
        #expect(single.readReceipt.generation != nil)
        #expect(single.items.contains { $0.content.contains("exponential backoff") })
        #expect(single.items.allSatisfy { !$0.content.contains("Restricted") && !$0.content.contains("Secret") })
        let signalSingle = try await env.kit.querySignal(env.handle, .init(query: env.fixture.query,
            signal: .init(kind: .dense, model: "lsa", scope: .wing(engineering)),
            mode: "only", limit: 4))
        #expect(signalSingle.items.contains { $0.content.contains("exponential backoff") })

        let multi = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering, operations], limit: 2)
        #expect(multi.readReceipt.generation == nil, "independent wing bases have no shared coordinate generation")
        #expect(multi.readReceipt.scopeGenerations?.count == 2)
        #expect(try ScopedLSAIndex.modelID(wingID: engineering) != ScopedLSAIndex.modelID(wingID: operations))
        #expect(multi.items.contains { $0.content.contains("exponential backoff") })
        #expect(multi.items.contains { $0.content.contains("supervisor restarts") })
        #expect(multi.items.allSatisfy { !$0.content.contains("Restricted") && !$0.content.contains("Secret") })
        let signalMulti = try await env.kit.querySignal(env.handle, .init(query: env.fixture.query,
            signal: .init(kind: .dense, model: "lsa", scope: .estate), mode: "only", limit: 2))
        #expect(signalMulti.items.contains { $0.content.contains("exponential backoff") })
        #expect(signalMulti.items.contains { $0.content.contains("supervisor restarts") })
        for item in multi.items {
            let expected = [single, operationsSingle].reduce(0.0) { total, wingRead in
                guard let rank = wingRead.items.firstIndex(where: { $0.id == item.id }) else { return total }
                return total + 1.0 / Double(61 + rank)
            }
            #expect(abs(item.score - expected) < 1e-12,
                    "multi-wing score is the sum of independent per-wing rank contributions")
        }
    }

    @Test("editing one live source rebuilds only its wing and removes its old evidence")
    func editInvalidatesOnlyOwningWing() async throws {
        let env = try await p04Environment()
        let engineering = try #require(env.wingIDs["engineering"])
        let operations = try #require(env.wingIDs["operations"])
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: engineering, now: env.now)
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: operations, now: env.now)
        let operationsBefore = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [operations], limit: 4).readReceipt.generation
        let old = try #require(env.captures[env.fixture.edit.sourceKey])
        let updated = try await env.kit.capture(env.handle, CaptureFrame(
            content: env.fixture.edit.replacementText, channel: .typed, room: "p04-wing-lsa",
            latticeAnchor: .udc("000"), addedBy: "p04-tests", embeddingModelID: "lsa-v1",
            lineageID: UUID(uuidString: old.source.id), wing: "engineering"), now: env.now.addingTimeInterval(TimeInterval(env.captures.count)))
        try await env.corpus.indexContent(id: updated.id, now: env.now.addingTimeInterval(1))
        let engineeringBuild = try await env.kit.rebuildWingLSA(env.handle, wingID: engineering,
            now: env.now.addingTimeInterval(1))
        #expect(engineeringBuild.completed && engineeringBuild.requested == 2)
        let engineeringRead = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering], limit: 8)
        #expect(engineeringRead.items.allSatisfy { !$0.content.contains("exponential backoff") })
        #expect(!engineeringRead.items.contains { $0.id == old.drawer.id })
        let operationsRead = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [operations], limit: 4)
        #expect(operationsRead.readReceipt.generation == operationsBefore)
        #expect(operationsRead.items.contains { $0.content.contains("supervisor restarts") })
    }

    @Test("a cancelled shadow rebuild leaves the old serving generation readable")
    func cancelledShadowBuildKeepsServingGeneration() async throws {
        let env = try await p04Environment()
        let engineering = try #require(env.wingIDs["engineering"])
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: engineering, now: env.now)
        let before = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering], limit: 4)
        let gate = P04PrePublishGate()
        let index = ScopedLSAIndex(storage: env.estateStorage, vectorStore: VectorStore(storage: env.estateStorage))
        let documents = env.fixture.wings[0].sources.filter(\.eligible).compactMap { source -> ScopedLSADocument? in
            guard let capture = env.captures[source.key] else { return nil }
            return ScopedLSADocument(id: capture.drawer.id, revision: 1,
                digest: CorpusContentDigest.digest(Data(capture.drawer.content.utf8)), text: capture.drawer.content)
        }
        let buildNow = env.now.addingTimeInterval(1)
        let rebuild = Task {
            try await index.buildWingLSA(.init(wingID: engineering, membershipRevision: "cancel-after-shadow",
                maxDocuments: 4, now: buildNow), cohort: documents,
                stillCurrent: { await gate.check() })
        }
        await gate.waitForThirdCheck()
        rebuild.cancel()
        await gate.release()
        let report = try await rebuild.value
        #expect(!report.completed && report.oldGeneration == before.readReceipt.generation)
        let after = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering], limit: 4)
        #expect(after.readReceipt.generation == before.readReceipt.generation)
        #expect(after.items.contains { $0.content.contains("exponential backoff") })
    }

    @Test("the public Q03 reader refuses a caller-supplied generation from another wing")
    func wrongGenerationIsRefused() async throws {
        let env = try await p04Environment()
        let engineering = try #require(env.wingIDs["engineering"])
        let operations = try #require(env.wingIDs["operations"])
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: engineering, now: env.now)
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: operations, now: env.now)
        _ = try await env.kit.rebuildWingLSA(env.handle, wingID: operations, now: env.now.addingTimeInterval(1))
        let operationsRead = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [operations], limit: 4)
        let wrongGeneration = try #require(operationsRead.readReceipt.generation)
        let engineeringRead = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
            wingIDs: [engineering], limit: 4)
        #expect(engineeringRead.readReceipt.generation != wrongGeneration)
        let thrown = await #expect(throws: ScopedLSAError.self) {
            try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query,
                wingIDs: [engineering], limit: 4, expectedGeneration: wrongGeneration)
        }
        if case .generationMismatch? = thrown {} else {
            Issue.record("expected generationMismatch, got \(String(describing: thrown))")
        }
    }
    @Test func automaticMissingBasisAndRepeatedMaintenanceAreScoped() async throws {
        let env = try await p04Environment()
        let first = try await env.kit.maintainScopedLSA(env.handle, now: env.now)
        #expect(first)
        let wings = env.wingIDs.values.sorted()
        let before = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query, wingIDs: wings)
        let repeated = try await env.kit.maintainScopedLSA(env.handle, now: env.now.addingTimeInterval(1))
        let after = try await env.kit.queryScopedLSA(env.handle, query: env.fixture.query, wingIDs: wings)
        #expect(repeated && before.readReceipt.scopeGenerations == after.readReceipt.scopeGenerations)
        let empty = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: [], lanes: ["dense"], now: env.now)
        #expect(empty.touchedWings.isEmpty && empty.rebuiltWings.isEmpty && empty.completed)
    }

    @Test func importTailRebuildsOnlyTheSourcesWing() async throws {
        let env = try await p04Environment()
        let engineering = try #require(env.wingIDs["engineering"])
        // Resolve selection from the fixture's named engineering cohort.
        let key = try #require(env.fixture.wings.first(where: { $0.key == "engineering" })?.sources.first(where: \.eligible)?.key)
        let selected = try #require(env.captures[key])
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: [selected.drawer.id], lanes: ["dense"], now: env.now)
        #expect(report.touchedWings == [engineering] && report.rebuiltWings == [engineering])
    }

}
