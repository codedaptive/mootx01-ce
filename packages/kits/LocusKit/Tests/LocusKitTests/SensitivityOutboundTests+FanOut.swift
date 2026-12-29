// SensitivityOutboundTests+FanOut.swift
//
// The fan-out part of SensitivityOutboundTests: a retraction reaches every live drawers
// subscription (S-290).

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {

    // MARK: - Fan-out (S-290)

    @Test func aRetractionReachesEveryLiveDrawersSubscription() async throws {
        let f = try await Fixture()
        let key = UUID()
        try await store(f.inner, "drawers", key, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        f.observer.feed("drawers")
        f.observer.feed("drawers")
        let inserts = observe(ceiling, "drawers", [.insert])
        let updates = observe(ceiling, "drawers", [.update, .delete])
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        for (output, label) in [(inserts, "the insert-only subscription"), (updates, "the update and delete subscription")] {
            expectTombstone(await output.next(label), "drawers", key, label)
            await output.quiet(label)
        }
    }

    @Test func aRetractionRaisedBeforeAnyDrawersSubscriptionIsHeldForTheFirst() async throws {
        let f = try await Fixture()
        let (drawer, fact, later) = (UUID(), UUID(), UUID())
        try await store(f.inner, "drawers", drawer, restricted)
        try await store(f.inner, "kg_facts", fact, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["kg_facts"])
        let upstream = f.observer.feed("drawers")
        let sent = change("drawers", .insert, later, row(later, 0))
        upstream.yield(sent)
        let first = observe(ceiling, "drawers")
        expectTombstone(await first.next("first held"), "drawers", drawer, "first held")
        expectTombstone(await first.next("second held"), "kg_facts", fact, "second held")
        expectUnchanged(await first.next("the upstream event after the held ones"), sent,
                        "the upstream event after the held ones")
        await first.quiet("the first subscription after the flush")
        f.observer.feed("drawers").finish()
        let second = await observe(ceiling, "drawers").drain("the second subscription")
        #expect(second.isEmpty, "the held tombstones went to the first subscription only: \(second)")
    }

    @Test func aRetractionAfterEveryDrawersSubscriptionEndedIsRefusedAsStreamTerminated() async throws {
        // The upstream ended.
        let key = UUID()
        let ended = try await Fixture()
        try await store(ended.inner, "drawers", key, restricted)
        let endedCeiling = SensitivityFilteredStorage(wrapping: ended.storage, ceiling: .secret, now: TestInstant.clock)
        ended.observer.feed("drawers").finish()
        let carried = await observe(endedCeiling, "drawers").drain("the ended subscription")
        #expect(carried.isEmpty, "the ended subscription carried nothing")
        await #expect(throws: SensitivityRetractionError.streamTerminated(table: "drawers", rowKey: key),
                      "upstream ended: refused as stream terminated") {
            try await endedCeiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        }
        #expect(endedCeiling.syncCeiling == .elevated, "upstream ended: the ceiling stays lowered")

        // The consumer went away while its upstream was live.
        let gone = try await Fixture()
        try await store(gone.inner, "drawers", key, restricted)
        let goneCeiling = SensitivityFilteredStorage(wrapping: gone.storage, ceiling: .secret, now: TestInstant.clock)
        gone.observer.feed("drawers")
        _ = goneCeiling.observer.observe(table: "drawers", events: everyEvent)
        await #expect(throws: SensitivityRetractionError.streamTerminated(table: "drawers", rowKey: key),
                      "consumer gone: refused as stream terminated") {
            try await goneCeiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        }
    }

    @Test func aDrawersSubscriptionWhoseUpstreamEndsFinishesAndIsDeregistered() async throws {
        let f = try await Fixture()
        let (key, seen) = (UUID(), UUID())
        try await store(f.inner, "drawers", key, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        let ending = f.observer.feed("drawers")
        let sent = change("drawers", .insert, seen, row(seen, 0))
        ending.yield(sent)
        ending.finish()
        f.observer.feed("drawers")
        let finished = observe(ceiling, "drawers")
        let live = observe(ceiling, "drawers")
        let received = await finished.drain("the subscription whose upstream ended")
        #expect(received.count == 1, "the ended subscription delivered its upstream event, then finished: \(received)")
        expectUnchanged(received.first, sent, "the ended subscription's event")
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        expectTombstone(await live.next("the live subscription"), "drawers", key, "the live subscription")
    }

    @Test func aRetractionRidesTheDrawersStreamOnly() async throws {
        let f = try await Fixture()
        let fact = UUID()
        try await store(f.inner, "kg_facts", fact, restricted)
        let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        for table in ["kg_facts", "tunnels", "drawers"] { f.observer.feed(table) }
        let facts = observe(ceiling, "kg_facts")
        let tunnels = observe(ceiling, "tunnels")
        let drawers = observe(ceiling, "drawers")
        try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["kg_facts"])
        expectTombstone(await drawers.next("the drawers subscription"), "kg_facts", fact, "the drawers subscription")
        await facts.quiet("the kg_facts subscription gets no retraction")
        await tunnels.quiet("the tunnels subscription gets no retraction")
    }

    // Swift deregisters in `onTermination` and after the forwarding loop ends;
    // the hub also removes outputs whose yield reports `.terminated`. The first
    // forwarding task is held in a values-less update's row read, so its loop
    // cannot end and deregister the ended consumer; only `onTermination` does,
    // before the next send. The contract shared with Rust: a dead
    // consumer does not block delivery to a live one, and with none live the
    // send is refused.
    @Test func aDroppedDrawersConsumerIsDeregisteredAtTheNextSend() async throws {
        let f = try await Fixture()
        let (key, updated) = (UUID(), UUID())
        try await store(f.inner, "drawers", key, restricted)
        let reads = GatedReads(base: f.inner.rowStore)
        let ceiling = SensitivityFilteredStorage(
            wrapping: ScriptedStorage(inner: f.inner, rows: reads, scripted: f.observer, fault: nil), ceiling: .secret,
            now: TestInstant.clock)
        f.observer.feed("drawers").yield(change("drawers", .update, updated, nil))
        f.observer.feed("drawers")
        let first = observe(ceiling, "drawers")
        let second = observe(ceiling, "drawers")
        await reads.entered("the first consumer's forwarding task")
        await first.end("the first consumer")
        await #expect(throws: Never.self, "a dead consumer does not prevent delivery to the live one") {
            try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        }
        expectTombstone(await second.next("the live consumer"), "drawers", key, "the live consumer")
        await second.end("the live consumer")
        await #expect(throws: SensitivityRetractionError.streamTerminated(table: "drawers", rowKey: key),
                      "the last live consumer ended: refused as stream terminated") {
            try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
        }
        reads.open()
    }
}
