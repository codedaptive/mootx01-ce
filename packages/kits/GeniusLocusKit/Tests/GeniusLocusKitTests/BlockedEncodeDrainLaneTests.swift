// BlockedEncodeDrainLaneTests.swift
//
// A record the encode drain gave up on is off both queue frontiers (the
// `.blocked` reply is terminal), so the `corpus_encode` lane reads idle while
// the record has no index. The `corpus_encode_blocked` lane carries it as
// pending, so a settle loop or build barrier that reads every lane cannot call
// the estate complete; the finisher's `encodeSettled` gate still keys on the
// queue alone. Twin of the Rust test
// `a_blocked_encode_record_is_owed_on_its_own_lane`.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite(
    "Blocked-encode drain lane",
    .enabled(
        if: ProcessInfo.processInfo.environment["GLK_LATENCY_TESTS"] == "1",
        "Drain-barrier suite: its wall-clock drain windows cannot hold while the full suite saturates every core; run in make test's isolated latency pass or GLK_LATENCY_TESTS=1 make test-one with --filter BlockedEncodeDrainLaneTests"))
struct BlockedEncodeDrainLaneTests {

    // slow: the injected non-busy failure must exhaust the drain's retry budget before repair.
    @Test("a blocked record is owed on its own lane and never gates the finisher")
    func blockedRecordIsOwedOnItsOwnLane() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "blocked-lane-owner")
        let estateStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: estateStorage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: estateStorage, owner: owner, now: fixedReferenceTime)

        // An attached corpus whose source, the estate, holds one drawer the
        // queue has a reference for.
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "quince marmalade blocked encode record", channel: .typed, room: "blocked-lane",
            latticeAnchor: .udc("000"), addedBy: "blocked-lane-owner", embeddingModelID: "deterministic"),
            now: now)
        let record = try #require(try await LocusDrawerCorpusContentSource(
            estate: try await kit.estate(for: handle)).record(for: drawer.id))
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)

        let healthy = try await kit.drainStatuses(handle, now: now)
        #expect(!healthy.contains { $0.name == DrainStatus.corpusEncodeBlockedName },
                "a healthy estate renders no blocked lane")

        // A failure that is not a busy store: the drain spends its attempt
        // budget and replies blocked.
        await corpus._armIngestFailureHook { _ in
            throw StorageError.backendError(underlying: "step: disk I/O error")
        }
        try await corpus.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)
        try await corpus.awaitIngestDrain(timeout: .seconds(30))
        // The healthy read cached the unqueued-owed count while the drawer had
        // no index and no blocked reply. Age that cache past its TTL so the
        // status read below recomputes the count on its own.
        let aged = Date().addingTimeInterval(GeniusLocusKit.encodeOwedCacheTTL + 1)
        await kit.setOwedClock { aged }

        let statuses = try await kit.drainStatuses(handle, now: now)
        let encode = try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
        #expect(encode.pending == 0 && encode.inFlight == 0, "the queue reads idle")
        let blocked = try #require(
            statuses.first { $0.name == DrainStatus.corpusEncodeBlockedName },
            "the blocked record is reported on its own lane")
        #expect(blocked.pending == 1)
        #expect(blocked.isDraining, "owed work reads as draining to a barrier")
        #expect(DrainStatus.encodeSettled(statuses),
                "the finisher's gate keys on the queue, not on the blocked lane")

        // Repair: once the record is indexed the lane drops away.
        await corpus._armIngestFailureHook(nil)
        try await corpus.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now.addingTimeInterval(1))
        try await corpus.awaitIngestDrain(timeout: .seconds(30))
        let repaired = try await kit.drainStatuses(handle, now: now.addingTimeInterval(1))
        #expect(!repaired.contains { $0.name == DrainStatus.corpusEncodeBlockedName })
        await corpus.dropIngestQueue()
    }
}
