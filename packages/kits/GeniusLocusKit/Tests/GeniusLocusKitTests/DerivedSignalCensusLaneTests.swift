// DerivedSignalCensusLaneTests.swift
// The derived-signal drain lanes report the duty census: pending before it counts, its count after.
// Design notes for the dense-lane and derived-signal suites: DenseLaneStatusTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// The derived-signal lanes read the duty queue's census (DutyCensus.swift):
/// on a fresh handle the estate owes a wing lexicon, yet the status reports
/// `census pending` and 0, so the status read did not load the wing cohort
/// (a count would have said 1); after the duty queue's census the status
/// carries that count with its age. Twin of Rust
/// `derived_signal_lanes_read_the_duty_census`.
@Suite("Derived-signal census lanes")
struct DerivedSignalCensusLaneTests {
    @Test("the status reports census pending before the queue counts, and the census count after")
    func statusReadsTheCensus() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "census-lane-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        for text in ["the api timeout is thirty seconds", "the api retries twice on timeout",
                     "grocery list apples and oranges", "the retry policy waits one second"] {
            let frame = CaptureFrame(content: text, channel: .typed, room: "census-lane-tests",
                                     latticeAnchor: .udc("000"), addedBy: "census-lane-tests",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: fixedReferenceTime)
            try await corpus.indexContent(id: drawer.id, now: fixedReferenceTime)
        }
        let lanes: [(String, DutyKind)] = [
            (DrainStatus.wingLexiconName, .wingLexicon),
            (DrainStatus.roomTopicsName, .roomTopics),
            (DrainStatus.latticeScoreName, .latticeScore),
        ]

        let fresh = try await kit.drainStatuses(handle, now: fixedReferenceTime)
        for (name, _) in lanes {
            let lane = try #require(fresh.first { $0.name == name })
            #expect(lane.pending == 0, "\(name) reads 0 before any census")
            #expect(lane.detail?.hasSuffix(", census pending") == true, "\(name): \(lane.detail ?? "nil")")
        }

        let now = Date()
        var counted: [String: Int] = [:]
        for (name, kind) in lanes {
            counted[name] = try await kit.dutyDebt(kind, in: handle, now: now)
        }
        #expect(counted[DrainStatus.wingLexiconName] == 1, "one wing with four admitted drawers is owed a lexicon")

        let after = try await kit.drainStatuses(handle, now: now)
        for (name, _) in lanes {
            let lane = try #require(after.first { $0.name == name })
            #expect(lane.pending == counted[name], "\(name) carries the census count")
            let detail = lane.detail ?? ""
            #expect(detail.hasPrefix("signal: "), "\(name): \(detail)")
            #expect(detail.range(of: #", census \d+s ago$"#, options: .regularExpression) != nil, "\(name): \(detail)")
        }
        #expect(DrainStatus.encodeSettled(after), "the derived-signal lanes never gate the encode barrier")
    }
}
