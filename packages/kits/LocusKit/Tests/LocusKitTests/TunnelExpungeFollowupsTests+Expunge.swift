// TunnelExpungeFollowupsTests+Expunge.swift
//
// The expunge part of TunnelExpungeFollowupsTests: the lineage read inside the expunge's transaction,
// siblings without a UUID id, and the one-transaction orphan seal.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension TunnelExpungeFollowupsTests {

    /// LOCUSKIT_SPEC § 5 B-8b: a sibling joins the target's lineage as the expunge opens its
    /// transaction. The expunge reads the chain inside that transaction, so it
    /// walks the sibling, scrubs it and lists it in `scrubbedIDs`; a chain read
    /// before the transaction would miss it.
    @Test("a sibling filed as the expunge opens is walked and scrubbed")
    func aSiblingFiledAsTheExpungeOpensIsWalked() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: now)
        let target = drawer(content: "target content")
        let sibling = drawer(content: "late sibling content")
        try await store.addDrawer(target, now: now)
        try await store.addDrawer(sibling, now: now)
        #expect(try await store.lineageChain(for: target.id) == [target.id], "before the race: no sibling")
        let lineage = try #require(try await row(base, target.id)["lineageID"])
        racing.stage(id: sibling.id, values: ["lineageID": lineage])

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "racing expunge", now: now)
        #expect(racing.applied, "the race was applied")
        #expect(outcome.scrubbedIDs == [target.id, sibling.id], "the sibling is scrubbed")
        #expect(outcome.refusedSiblingIDs.isEmpty)
        let after = try await row(base, sibling.id)
        #expect(after["content"] == .text(""), "the sibling's content is zeroed")
        guard case .some(.bitmap(let adjective)) = after["adjectiveBitmap"] else {
            Issue.record("no adjectiveBitmap"); return
        }
        #expect(adjective & 63 == Int64(State.tombstoned.rawValue), "tombstoned")
    }

    /// LOCUSKIT_SPEC § 5 B-8b: a sibling whose id is not a UUID (free text, 32 bare hex
    /// digits, braces, a urn prefix) is reported as refused and left
    /// byte-identical, and the target is still erased. A control sibling with
    /// a UUID id is scrubbed. The once-accepted sibling rule is pinned by
    /// `ExpungeEverAcceptedTests`.
    @Test("a sibling without a UUID id is refused and left byte-identical, and the target is still erased")
    func aSiblingWithoutAUUIDIdIsRefused() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer(content: "target content")
        try await store.addDrawer(target, now: now)
        let lineage = try #require(try await row(storage, target.id)["lineageID"])
        let control = drawer(content: "control content")
        try await store.addDrawer(control, now: now)
        try await overwrite(storage, control.id, ["lineageID": lineage])
        let hex = UUID().uuidString.replacingOccurrences(of: "-", with: "")
        let oddIDs = ["sibling-not-a-uuid", hex, "{\(UUID().uuidString)}", "urn:uuid:\(UUID().uuidString)"]
        for odd in oddIDs {
            let filed = drawer(content: "odd sibling content")
            try await store.addDrawer(filed, now: now)
            try await overwrite(storage, filed.id, ["lineageID": lineage, "id": .text(odd)])
        }
        // An already tombstoned sibling with a non-UUID id is re-zeroed: that
        // branch needs no audit row key.
        let tombstonedOdd = "tombstoned-not-a-uuid"
        let filedTombstoned = drawer(content: "tombstoned odd content")
        try await store.addDrawer(filedTombstoned, now: now)
        try await overwrite(storage, filedTombstoned.id, ["lineageID": lineage, "id": .text(tombstonedOdd),
            "adjectiveBitmap": .bitmap(Int64(State.tombstoned.rawValue))])
        var before: [StorageRow] = []
        for odd in oddIDs { before.append(try await row(storage, odd)) }

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "expunge", now: now)

        #expect(Set(outcome.refusedSiblingIDs) == Set(oddIDs), "every odd id is reported as refused")
        #expect(Set(outcome.scrubbedIDs) == [target.id, control.id, tombstonedOdd],
                "the target, the UUID sibling and the tombstoned odd sibling are scrubbed")
        #expect(try await row(storage, tombstonedOdd)["content"] == .text(""), "the tombstoned odd sibling is re-zeroed")
        #expect(outcome.scrubbedIDs.first == target.id, "the target comes first")
        #expect(try await row(storage, target.id)["content"] == .text(""), "the target is erased")
        for (odd, kept) in zip(oddIDs, before) {
            #expect(try await row(storage, odd).values == kept.values, "\(odd): left byte-identical")
        }
    }

    /// LOCUSKIT_SPEC § 5 B-8a: a peer's write commits as the orphan seal opens its
    /// transaction. The sealed `expungeOrphan` event records the bitmaps the
    /// row holds at the seal, from one read inside the transaction; a seal
    /// with no transaction would never meet the race.
    @Test("the orphan seal records the row as it stands inside its transaction")
    func theOrphanSealIsOneTransaction() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: now)
        let d = drawer(content: "sealed content")
        try await store.addDrawer(d, now: now)
        guard case .some(.bitmap(let adjective)) = try await row(base, d.id)["adjectiveBitmap"] else {
            Issue.record("no adjectiveBitmap"); return
        }
        let raced = (adjective & ~63) | Int64(State.withdrawn.rawValue)
        racing.stage(id: d.id, values: ["adjectiveBitmap": .bitmap(raced)])

        try await store.sealExpungeOrphanForSweep(drawerId: d.id, changedBy: "sweep",
                                                  now: EpochMillis.from(now) + 1)
        #expect(racing.applied, "the race was applied")
        let events = try await store.auditEventsForRow(try #require(UUID(uuidString: d.id)))
        let orphan = try #require(events.first { $0.verb == "expungeOrphan" }, "an orphan event")
        #expect(orphan.afterBitmaps.adjective == raced, "the event records the row's bitmap at the seal")
    }
}
