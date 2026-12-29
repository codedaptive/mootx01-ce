// AriaV2DrainStatusLaneTests.swift
//
// Drain lane membership, report order, and status through the live v2 dispatcher:
// which lanes `moot_drain_status` lists, and the idle state and counts of `fact_extraction`.
//
// Rust twins: rust/tests/aria_v2_drain_status_lane_tests.rs

import CorpusKit
import EngramLib
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import AriaMCP

private struct DrainConstantProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID = "drain-test-model"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { .zero }
    func embedFloat(_ text: String) async throws -> [Float] {
        text.isEmpty ? [] : Array(repeating: 0.05, count: 384)
    }
}

@Suite("ARIA v2 drain status lanes")
struct AriaV2DrainStatusLaneTests {
    private func openEstate() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-drain-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        return (ToolDispatcher(kit: kit, handle: handle), kit, handle, estate)
    }

    @Test func drainStatusListsLanesInGeniusLocusKitReportOrder() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let (dispatcher, kit, handle, estate) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }
        try await kit.provisionEmbeddingProvider("encoder", for: handle)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate),
            models: [.lsa(provider: DrainConstantProvider())])
        try await kit.registerCorpus(corpus, for: handle)

        let expected = try await kit.drainStatuses(handle, now: now).map(\.name)
        let result = try await dispatcher.dispatch(name: "moot_drain_status", arguments: .object([:]))
        let drains = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["drains"]?.arrayValue)
        let actual = try drains.map { try #require($0.objectValue?["name"]?.stringValue) }
        #expect(expected.count >= 4)
        #expect(expected != expected.sorted())
        #expect(actual == expected)
    }

    @Test(arguments: [false, true])
    func drainStatusListsFactExtractionAlways(extractionOn: Bool) async throws {
        let (dispatcher, kit, handle, _) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }
        if extractionOn {
            try await kit.permitFactExtractionForTesting(for: handle, now: Date())
            try await kit.provisionPreference(.factExtraction, .on, for: handle, now: Date())
        }

        let result = try await dispatcher.dispatch(name: "moot_drain_status", arguments: .object([:]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(Set(data.keys) == Set(["drains"]))
        let drains = try #require(data["drains"]?.arrayValue)
        #expect(drains.count == 1)
        let lane = try #require(drains.first?.objectValue)
        #expect(lane["name"] == .string("fact_extraction"))
        #expect(lane["state"] == .string("idle"))
        #expect(lane["pending"] == .integer(0))
        if extractionOn {
            #expect(lane["rejected"] == .integer(0))
            #expect(lane["detail"]?.stringValue?.contains("ready: 0") == true)
        } else {
            #expect(lane["rejected"] == nil)
            #expect(lane["detail"] == .string("fact_extraction off"))
        }
    }

    @Test(arguments: [false, true])
    func drainStatusListsSpanLanesWhileProviderIsEncoder(encoder: Bool) async throws {
        let (dispatcher, kit, handle, _) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }
        if encoder {
            try await kit.provisionEmbeddingProvider("encoder", for: handle)
        }
        let result = try await dispatcher.dispatch(name: "moot_drain_status", arguments: .object([:]))
        let drains = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["drains"]?.arrayValue)
        let spans = drains.compactMap(\.objectValue).filter { $0["name"] == .string("span_encode") }
        let facts = drains.compactMap(\.objectValue).filter { $0["name"] == .string("facts.vectors") }
        #expect(spans.count == (encoder ? 1 : 0))
        #expect(facts.count == (encoder ? 1 : 0))
        if encoder {
            let span = try #require(spans.first)
            let fact = try #require(facts.first)
            #expect(span["pending"] == .integer(0))
            #expect(fact["pending"] == .integer(0))
            let spanDetail = try #require(span["detail"]?.stringValue)
            let factDetail = try #require(fact["detail"]?.stringValue)
            #expect(spanDetail == factDetail)
        }
    }

    @Test(arguments: [false, true])
    func drainStatusListsDerivedLanesWhileCorpusIsRegistered(registered: Bool) async throws {
        let (dispatcher, kit, handle, estate) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }
        if registered {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let corpus = try await CorpusContentEngine(
                storage: storage,
                configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
                source: LocusDrawerCorpusContentSource(estate: estate),
                models: [.lsa(provider: DrainConstantProvider())])
            try await kit.registerCorpus(corpus, for: handle)
        }
        let result = try await dispatcher.dispatch(name: "moot_drain_status", arguments: .object([:]))
        let drains = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["drains"]?.arrayValue)
        for name in ["retrain_basis", "wing_lexicon", "room_topics", "lattice_score"] {
            let lanes = drains.compactMap(\.objectValue).filter { $0["name"] == .string(name) }
            #expect(lanes.count == (registered ? 1 : 0), "lane: \(name)")
            if registered {
                let lane = try #require(lanes.first)
                #expect(lane["detail"]?.stringValue?.hasPrefix("signal:") == true, "lane: \(name)")
            }
        }
    }
}
