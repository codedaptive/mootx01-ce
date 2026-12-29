// ReadUpReaderAxisTests+ExpungeUnlock.swift
//
// Vectors 1 and 2 of ReadUpReaderAxisTests: the expunge unlock on the target's tier and on each
// lineage sibling's tier.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension ReadUpReaderAxisTests {

    // MARK: - Vector 1: expunge unlock on the target's tier

    /// For every raw and every ceiling, a live target (state active) is skipped,
    /// unchanged and counted in `skippedAboveUnlock`, iff its tier read up
    /// exceeds the ceiling. Otherwise it is tombstoned (state 33) and named in
    /// `scrubbedIDs`. Raws 33-63 are secret, so they are skipped under every
    /// ceiling below secret.
    @Test("expunge target sensitivity: under every ceiling, a live target at raw 0...63 is skipped iff its tier read up exceeds the ceiling")
    func expungeTargetSensitivityIsReadUp() async throws {
        var mismatches: [String] = []
        // One store holds every (ceiling, raw) case: 4 x 64 targets, each on its
        // own lineage, filed in one capture and moved to their raws in one
        // transaction. A target has no sibling and no other spelling, so each
        // expunge reads and writes only its own drawer row.
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        let raws = Array(Int64(0)...63)
        let sweeps: [(ceiling: AdjectiveSensitivity, targets: [Drawer])] = ceilings.map { ceiling in
            (ceiling, raws.map { drawer("target at raw \($0) under \(ceiling)") })
        }
        try await store.insertCaptureBatch(sweeps.flatMap(\.targets), now: now)
        let rawWrites: [(id: String, raw: Int64)] = sweeps.flatMap { Array(zip($0.targets.map(\.id), raws)) }
        try await storage.transaction { txn in
            for (id, raw) in rawWrites {
                _ = try await txn.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(raw << 6)],
                    where: .eq(Column(table: "drawers", name: "id"), .text(id)))
            }
        }
        for (ceiling, targets) in sweeps {
            for (raw, target) in zip(raws, targets) {
                let before = try await row(storage, table: "drawers", id: target.id)

                let outcome: DrawerStore.ExpungeOutcome
                do {
                    outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                           reason: "target sensitivity", now: now,
                                                           sensitivityCeiling: ceiling)
                } catch {
                    mismatches.append("ceiling \(ceiling), raw \(raw): threw \(error)")
                    continue
                }
                let after = try await row(storage, table: "drawers", id: target.id)
                let expectSkipped = contractTier(raw).rawValue > ceiling.rawValue
                if expectSkipped {
                    let skippedOK = outcome.skippedAboveUnlock == 1 && outcome.scrubbedIDs.isEmpty
                    if !skippedOK || after.values != before.values {
                        mismatches.append("ceiling \(ceiling), raw \(raw): expected skipped and byte-identical, got scrubbed \(outcome.scrubbedIDs), skipped \(outcome.skippedAboveUnlock)")
                    }
                } else {
                    let tombstoned = outcome.scrubbedIDs == [target.id] && outcome.skippedAboveUnlock == 0
                    if !tombstoned || adjective(after).map({ $0 & 63 }) != Int64(State.tombstoned.rawValue) {
                        mismatches.append("ceiling \(ceiling), raw \(raw): expected tombstoned, got scrubbed \(outcome.scrubbedIDs), skipped \(outcome.skippedAboveUnlock)")
                    }
                }
            }
        }
        #expect(mismatches.isEmpty,
                "target sensitivity: \(mismatches.count) (ceiling, raw) pairs decode wrong: \(mismatches.joined(separator: "; "))")
    }

    // MARK: - Vector 2: expunge unlock on each lineage sibling's tier

    /// A normal target with one lineage sibling at raw 0...63. Under a
    /// restricted ceiling the sibling is expunged iff its tier read up is at
    /// most restricted (raw 0-32); otherwise it is skipped, counted in
    /// `skippedAboveUnlock`, never named, and left byte-identical. Under a
    /// secret ceiling every raw is expunged.
    // slow: 2 ceilings x 64 raws = 128 gated expunges on two 128-row SQLite stores; each tombstones its target and 97 also tombstone the sibling, each tombstone a gated write with a content-fingerprint refresh, an audit append and an erasure-ledger entry.
    @Test("expunge sibling sensitivity: a sibling at raw 0...63 is expunged iff its tier read up is within the ceiling; under secret every raw is expunged")
    func expungeSiblingSensitivityIsReadUp() async throws {
        var mismatches: [String] = []
        for ceiling in [AdjectiveSensitivity.restricted, .secret] {
            // Each ceiling sweep has its own store, seeded in one capture: 64
            // targets and 64 siblings, each on its own lineage. No case needs
            // another case's rows.
            let storage = TestStorage.sqlite(TestStorage.tempURL())
            let store = try await DrawerStore(storage: storage, now: now)
            let targets = (Int64(0)...63).map { drawer("target for sibling at raw \($0)") }
            let siblings = (Int64(0)...63).map { drawer("sibling at raw \($0)") }
            try await store.insertCaptureBatch(targets + siblings, now: now)
            for (raw, (target, sibling)) in zip(Int64(0)...63, zip(targets, siblings)) {
                let lineage = try #require(try await row(storage, table: "drawers", id: target.id)["lineageID"])
                // The sibling is filed on its own lineage, then moved onto the
                // target's. Filing it on the target's lineage would run the
                // supersession cascade at capture against the target, which
                // is not what this vector sets up.
                try await overwrite(storage, table: "drawers", id: sibling.id,
                                    ["lineageID": lineage, "adjectiveBitmap": .bitmap(raw << 6)])
                let siblingBefore = try await row(storage, table: "drawers", id: sibling.id)

                let outcome: DrawerStore.ExpungeOutcome
                do {
                    outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                           reason: "sibling sensitivity", now: now,
                                                           sensitivityCeiling: ceiling)
                } catch {
                    mismatches.append("ceiling \(ceiling), sibling raw \(raw): threw \(error)")
                    continue
                }
                let siblingAfter = try await row(storage, table: "drawers", id: sibling.id)
                let expectExpunged = contractTier(raw).rawValue <= ceiling.rawValue
                if expectExpunged {
                    if outcome.scrubbedIDs != [target.id, sibling.id] || outcome.skippedAboveUnlock != 0 {
                        mismatches.append("ceiling \(ceiling), sibling raw \(raw): expected expunged, got scrubbed \(outcome.scrubbedIDs), skipped \(outcome.skippedAboveUnlock)")
                    }
                } else {
                    let skippedOK = outcome.scrubbedIDs == [target.id] && outcome.skippedAboveUnlock == 1
                    if !skippedOK || siblingAfter.values != siblingBefore.values {
                        mismatches.append("ceiling \(ceiling), sibling raw \(raw): expected skipped and byte-identical, got scrubbed \(outcome.scrubbedIDs), skipped \(outcome.skippedAboveUnlock)")
                    }
                }
                if !outcome.refusedSiblingIDs.isEmpty {
                    mismatches.append("ceiling \(ceiling), sibling raw \(raw): a sibling was named as refused: \(outcome.refusedSiblingIDs)")
                }
            }
        }
        #expect(mismatches.isEmpty,
                "sibling sensitivity: \(mismatches.count) (ceiling, raw) pairs decode wrong: \(mismatches.joined(separator: "; "))")
    }
}
