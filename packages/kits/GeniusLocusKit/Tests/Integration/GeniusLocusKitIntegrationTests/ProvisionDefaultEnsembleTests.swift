// ProvisionDefaultEnsembleTests.swift
//
// Payoff proof THROUGH the GLK provision default.
//
// The CorpusKit-level payoff test (DefaultEnsembleRecallPayoffTests) proves the
// ensemble un-pins recall when a Corpus is built directly from
// CorpusEnsemble.defaultEnsemble(). THIS test proves the production seam: that
// `GeniusLocusKit.provision(...)` — called with NO explicit embedding argument,
// exactly as every production caller (EstateAdmin, the ARIA_MCP server's
// provision path) calls it — wires the Corpus on the default ensemble (RI-only by default).
//
// If the provision default ever silently changes, the
// per-signal provenance assertion below fails immediately.
//
// Determinism: `now` is fixed and the default RI provider is deterministic.
// No Date() in the engine path.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitWholeRecordDense
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Provision wires the configured default ensemble", .serialized, .scratchDirectory)
struct ProvisionDefaultEnsembleTests {

    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private let docs: [(id: String, text: String)] = [
        ("space-1", "rocket launch orbit satellite spacecraft mission"),
        ("space-2", "astronaut spacecraft orbit station module docking"),
        ("space-3", "telescope galaxy star planet nebula cosmos observation"),
        ("cook-1", "recipe oven bake bread flour yeast dough"),
        ("cook-2", "saute pan onion garlic simmer sauce stove"),
        ("cook-3", "knife chop vegetable dice prep cutting board"),
        ("garden-1", "soil seed plant water sunlight grow sprout"),
        ("garden-2", "prune shrub hedge trim branch leaf foliage")
    ]

    private func scratchURL() -> URL {
        TestScratch.directory
            .appendingPathComponent("glk-provision-ensemble-\(UUID().uuidString).sqlite3")
    }

    /// A SQLite storage at a fresh path, with the token the classifier read
    /// from the path before the storage was built.
    private func sqliteStorage() throws -> (any Storage, NewEstateDatabase) {
        let url = scratchURL()
        let newDatabase = try newEstateDatabase(at: url)
        return (try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0))), newDatabase)
    }

    private func glkParams() -> EstateProvisionParams {
        // lifetime: .ephemeral prevents the SQLite-backed estate from writing an
        // Ed25519 identity key to the real Keychain during test runs.
        EstateProvisionParams(
            estateName: "EnsembleEstate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral)
    }

    private func rankedIDs(_ outcome: FloatLaneOutcome) -> [String] {
        if case .hits(let pairs) = outcome { return pairs.map(\.itemID) }
        return []
    }

    /// Provision a GLK estate with NO explicit embedding argument (the default),
    /// capture a diverse corpus through the ATTACHED production path (Drawer
    /// rows are canonical; the engine indexes them via the LocusKit adapter),
    /// and reindex (trains the trainable signals). Returns the registered
    /// engine plus the drawer-ID → cluster map (attached mode assigns Drawer
    /// IDs at capture; content mutation through CorpusKit is rejected).
    /// `train: false` inspects the provisioned slots without preparing recall data.
    private func provisionAndTrain(
        _ kit: GeniusLocusKit, train: Bool = true
    ) async throws -> (corpus: CorpusContentEngine, clusters: [String: String]) {
        let (storage, newDatabase) = try sqliteStorage()
        let owner = OwnerCredentials(ownerIdentifier: "ensemble-default-test")
        // The production call shape: NO embeddingModels argument → the flipped
        // default (CorpusEnsemble.defaultEnsemble()).
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: glkParams(), now: now)
        // Reach the engine the provision path wired (internal; @testable).
        let corpus = try #require(await kit.corpusKits[handle],
                                  "provision(.glk) must register a Corpus engine")
        guard train else { return (corpus, [:]) }
        var clusters: [String: String] = [:]
        for doc in docs {
            let frame = CaptureFrame(
                content: doc.text, channel: .typed, room: "ensemble",
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "ensemble-test", embeddingModelID: "ensemble-v1")
            let drawer = try await kit.capture(handle, frame, mode: .impatient, now: now)
            clusters[drawer.id] = String(doc.id.prefix(while: { $0 != "-" }))
        }
        try await corpus.reindex(now: now)
        return (corpus, clusters)
    }

    // Verify that the provision default wires the expected default ensemble:
    // Random Indexing alone; LSA is wing-scoped (ADR-032), not a default slot.
    @Test("provision default wires the configured default ensemble")
    func provisionWiresDefaultEnsemble() async throws {
        let kit = GeniusLocusKit()
        // The slot IDs are wired by provision, before any document is trained.
        let (corpus, _) = try await provisionAndTrain(kit, train: false)

        // The held provider slots, in slot order, as the engine reports them.
        let modelIDs = await corpus.providerGenerations().map(\.modelID)
        #expect(
            modelIDs == ["random-indexing-v1"],
            "provision default must wire the RI-only default ensemble, got \(modelIDs)")
    }

    // Recall un-pins through the provision path: varied queries → distinct top hits.
    // slow: the production provision/attached-capture path trains the default RI signal on all eight documents, then recalls three distinct clusters.
    @Test("recall un-pins through the provision default")
    func recallUnpinsThroughProvision() async throws {
        let kit = GeniusLocusKit()
        let (corpus, clusters) = try await provisionAndTrain(kit)

        let queries: [(probe: String, cluster: String)] = [
            ("orbit spacecraft mission", "space"),
            ("bake bread oven", "cook"),
            ("plant soil water grow", "garden")
        ]
        var topHits: [String] = []
        for q in queries {
            let ids = rankedIDs(await corpus.floatNearest(query: q.probe, limit: 3))
            let top = try #require(ids.first, "query '\(q.probe)' must return hits")
            #expect(clusters[top] == q.cluster,
                    "query '\(q.probe)' top '\(top)' must be in cluster '\(q.cluster)'")
            topHits.append(top)
        }
        #expect(Set(topHits).count == queries.count,
                "varied queries must recall DISTINCT top docs (un-pinned), got \(topHits)")
    }
}
