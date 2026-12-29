// TieredContradictionSearchTests+EstateSeam.swift
// TieredContradictionSearchTests: the estate-level cases, end to end (suite declared in TieredContradictionSearchTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import SubstrateTypes
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension TieredContradictionSearchTests {

    // MARK: - Estate seam (end-to-end)

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    private static let modelID = "minilm-v6"

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle, VectorStore) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "tiered-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit, handle, vectorStore)
    }

    /// Capture a drawer (deterministic event time) and file a vector.
    @discardableResult
    private func plant(
        _ content: String,
        engram: Fingerprint256,
        eventTime: Date = TieredContradictionSearchTests.t0,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        vectorStore: VectorStore
    ) async throws -> Drawer {
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed,
            room: "study",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "tiered-tests",
            embeddingModelID: Self.modelID,
            eventTime: eventTime), now: eventTime)
        try await vectorStore.addVector(
            itemID: drawer.id, engram: engram, modelID: Self.modelID,
            modelVersion: "1.0", filedAt: Self.t0)
        return drawer
    }

    /// File the typed proof pair: two Employer facts on one coordinate
    /// with exclusive values, anchored to the two drawers.
    private func proveTyped(
        _ subject: String, _ a: Drawer, _ b: Drawer,
        kit: GeniusLocusKit, handle: EstateHandle
    ) async throws {
        _ = try await kit.captureKGFact(
            handle, subject: subject, predicate: "Employer",
            object: "Acme Robotics", sourceDrawerID: a.id, now: Self.t0)
        _ = try await kit.captureKGFact(
            handle, subject: subject, predicate: "Employer",
            object: "Beta Corp", sourceDrawerID: b.id, now: Self.t0)
    }

    @Test("single tier-3 run finds value divergence through the shared hunt retrieval")
    func singleTier3RunFindsValueDivergence() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let a = try await plant("the api timeout is 30 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant("the api timeout is 90 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.tieredContradictionSearch(
            in: handle, tier: .lexicalValue, topK: 5, now: Self.t0)

        #expect(report.mode == .single(.lexicalValue))
        #expect(report.tier1.isEmpty)
        #expect(report.tier2.isEmpty)
        #expect(report.tier3.count == 1)
        let finding = try #require(report.tier3.first)
        #expect(finding.tier == .lexicalValue)
        #expect(finding.cueKind == "value_divergence")
        #expect(finding.pairKey == TieredContradictionCore.pairKey(a.id, b.id))
        #expect(Set([finding.drawerA, finding.drawerB]) == Set([a.id, b.id]))
        #expect(finding.score != nil)
        #expect(finding.sourceSnippet?.isEmpty == false)
        #expect(finding.targetSnippet?.isEmpty == false)
        #expect(finding.resultID == nil)
        #expect(report.tier3Counts == TierLaneCounts(
            fetched: 1, returned: 1, promotedAway: 0, backfilled: 0))
        #expect(report.diagnostics.vectorStoreAvailable)
        #expect(report.diagnostics.probesScanned > 0)
        // Read-and-report only: the search filed nothing.
        let estate = try await kit.estate(for: handle)
        let tunnels = try await estate.allTunnels().filter { $0.kind == .contradicts }
        #expect(tunnels.isEmpty)
    }

    @Test("a single-tier run applies NO cross-tier dedup — the purpose-run answers its own question")
    func singleTierRunDoesNotCrossDedup() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let a = try await plant("the api timeout is 30 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant("the api timeout is 90 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        try await proveTyped("Sarah Chen C0", a, b, kit: kit, handle: handle)
        let key = TieredContradictionCore.pairKey(a.id, b.id)

        // The pair is a tier-1 proof…
        let tier1Run = try await kit.tieredContradictionSearch(
            in: handle, tier: .typedProven, topK: 5, now: Self.t0)
        #expect(tier1Run.tier1.contains { $0.pairKey == key })

        // …and STILL appears in a purpose-run tier-3 report.
        let tier3Run = try await kit.tieredContradictionSearch(
            in: handle, tier: .lexicalValue, topK: 5, now: Self.t0)
        #expect(tier3Run.tier3.contains { $0.pairKey == key })
        #expect(tier3Run.tier3Counts.promotedAway == 0)
    }

    @Test("synthesis promotes the typed proof; tier sections stay separate and deterministic")
    func synthesisPromotesTypedProofOverLexical() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        // Pair 1 — typed proof AND lexical value divergence.
        let a = try await plant("the api timeout is 30 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant("the api timeout is 90 seconds", engram: near,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        try await proveTyped("Sarah Chen C0", a, b, kit: kit, handle: handle)
        // Pair 2 — structural negation cue only (tier 2), own cluster.
        let c = try await plant("Bob lives in Paris", engram: near2,
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let d = try await plant("Bob does not live in Paris", engram: near2,
                                kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.tieredContradictionSearch(
            in: handle, topK: 5, now: Self.t0)

        let provenKey = TieredContradictionCore.pairKey(a.id, b.id)
        let negationKey = TieredContradictionCore.pairKey(c.id, d.id)
        #expect(report.mode == .synthesis)
        // The proven pair renders at tier 1 ONLY.
        #expect(report.tier1.count == 1)
        #expect(report.tier1.first?.pairKey == provenKey)
        #expect(report.tier1.first?.sensitivityCeilingRaw
                == AdjectiveSensitivity.normal.rawValue)
        #expect(!report.tier3.contains { $0.pairKey == provenKey })
        #expect(report.tier3Counts.promotedAway == 1)
        // The negation pair stays at tier 2, untouched by promotion.
        #expect(report.tier2.count == 1)
        #expect(report.tier2.first?.pairKey == negationKey)
        #expect(report.tier2.first?.cueKind == "negation_asymmetry")

        // Determinism: the identical estate state yields the identical
        // report, section for section.
        let again = try await kit.tieredContradictionSearch(
            in: handle, topK: 5, now: Self.t0)
        #expect(again == report)
    }

    @Test("tier-1 lane ranks newest endpoint first end-to-end and fetches exactly topK")
    func tier1LaneRanksByRecencyEndToEnd() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let older1 = try await plant(
            "claim one", engram: near,
            eventTime: Date(timeIntervalSince1970: 1_600_000_000),
            kit: kit, handle: handle, vectorStore: vectorStore)
        let older2 = try await plant(
            "claim two", engram: near,
            eventTime: Date(timeIntervalSince1970: 1_600_000_000),
            kit: kit, handle: handle, vectorStore: vectorStore)
        let newer1 = try await plant(
            "claim three", engram: near2,
            eventTime: Date(timeIntervalSince1970: 1_650_000_000),
            kit: kit, handle: handle, vectorStore: vectorStore)
        let newer2 = try await plant(
            "claim four", engram: near2,
            eventTime: Date(timeIntervalSince1970: 1_650_000_000),
            kit: kit, handle: handle, vectorStore: vectorStore)
        try await proveTyped("Sarah Chen C0", older1, older2, kit: kit, handle: handle)
        try await proveTyped("Noor Haddad C1", newer1, newer2, kit: kit, handle: handle)

        let report = try await kit.tieredContradictionSearch(
            in: handle, tier: .typedProven, topK: 1, now: Self.t0)
        #expect(report.tier1.count == 1)
        #expect(report.tier1.first?.pairKey
                == TieredContradictionCore.pairKey(newer1.id, newer2.id))
        // Both pairs qualified; the tier-1 fetch budget (exactly topK)
        // trimmed to the newest.
        #expect(report.diagnostics.tier1Candidates == 2)
        #expect(report.tier1Counts == TierLaneCounts(
            fetched: 1, returned: 1, promotedAway: 0, backfilled: 0))
    }

    @Test("empty estate, missing vector store, and non-positive topK all answer deterministically")
    func emptyEstateAndGuards() async throws {
        // Empty estate with a vector store: empty sections, honest zeros.
        let (kit, handle, _) = try await makeKit()
        let empty = try await kit.tieredContradictionSearch(
            in: handle, topK: 5, now: Self.t0)
        #expect(empty.tier1.isEmpty && empty.tier2.isEmpty && empty.tier3.isEmpty)
        #expect(empty.diagnostics.probesScanned == 0)
        #expect(empty.diagnostics.vectorStoreAvailable)

        // No vector store: the lexical lanes are honest no-ops; the
        // typed lane still runs (it needs no vectors).
        let bare = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "tiered-tests-bare")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let bareHandle = try await bare.open(storage: storage, owner: owner, now: Self.t0)
        let bareReport = try await bare.tieredContradictionSearch(
            in: bareHandle, topK: 5, now: Self.t0)
        #expect(!bareReport.diagnostics.vectorStoreAvailable)
        #expect(bareReport.tier2.isEmpty && bareReport.tier3.isEmpty)

        // topK <= 0: deterministic empty report, no throw, no work.
        let zero = try await kit.tieredContradictionSearch(
            in: handle, topK: 0, now: Self.t0)
        #expect(zero == TieredContradictionReport.empty(mode: .synthesis))
        let negative = try await kit.tieredContradictionSearch(
            in: handle, tier: .lexicalValue, topK: -3, now: Self.t0)
        #expect(negative == TieredContradictionReport.empty(mode: .single(.lexicalValue)))
    }
}
