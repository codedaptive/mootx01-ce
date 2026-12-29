// ReadUpReaderAxisTests+ExpungeStateDecode.swift
//
// Vector 3 of ReadUpReaderAxisTests: the expunge state decode.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension ReadUpReaderAxisTests {

    // MARK: - Vector 3: expunge state decode

    /// The observed expunge outcome of the filed normal `target` once moved to
    /// state raw `raw`, under a secret ceiling. The row is classified by what
    /// the outcome reports and whether the stored row changed.
    private func expungeStateOutcome(_ store: DrawerStore, _ storage: any Storage, target: Drawer,
                                     raw: Int64) async throws -> String {
        try await overwrite(storage, table: "drawers", id: target.id, ["adjectiveBitmap": .bitmap(raw)])
        let before = try await row(storage, table: "drawers", id: target.id)
        let kind: String
        do {
            let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                       reason: "state decode", now: now,
                                                       sensitivityCeiling: .secret)
            if outcome.scrubbedIDs == [target.id] {
                kind = "tombstoned"
            } else if outcome.skippedAboveUnlock == 1 && outcome.scrubbedIDs.isEmpty {
                kind = "skipped"
            } else {
                kind = "other: scrubbed \(outcome.scrubbedIDs), skipped \(outcome.skippedAboveUnlock)"
            }
        } catch LocusKitError.disciplineViolation(_, _, _) {
            kind = "refused S-3"
        } catch LocusKitError.invalidContent(_) {
            kind = "refused by the gate"
        } catch {
            kind = "threw \(error)"
        }
        let after = try await row(storage, table: "drawers", id: target.id)
        return "\(kind), row \(after.values == before.values ? "unchanged" : "changed")"
    }

    /// Every undeclared state raw (4-15, 20-31, 34-63) decodes to `.rejected`
    /// (raw 32), so its expunge outcome equals raw 32's. Raw 33 is already
    /// tombstoned: the gate refuses the tombstone-to-tombstone transition and
    /// leaves the row unchanged. The declared raws take the outcome recorded in
    /// `declaredOutcomes`, which is the observed behaviour of the current code.
    @Test("expunge state: every undeclared state raw 0...63 takes raw 32's outcome; raw 33 and the declared raws take their tabled outcomes")
    func expungeStateUndeclaredRawsTakeTheRaw32Outcome() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        // The 64 targets have distinct lineages and are filed in one capture;
        // no case needs another case's rows.
        let targets = (Int64(0)...63).map { drawer("state target at raw \($0)") }
        try await store.insertCaptureBatch(targets, now: now)
        var outcomes: [Int64: String] = [:]
        for (raw, target) in zip(Int64(0)...63, targets) {
            outcomes[raw] = try await expungeStateOutcome(store, storage, target: target, raw: raw)
        }

        var mismatches: [String] = []
        if Set(Self.declaredOutcomes.keys) != declaredStates {
            mismatches.append("declaredOutcomes covers \(Set(Self.declaredOutcomes.keys).sorted()), expected \(declaredStates.sorted())")
        }
        let rejectedOutcome = outcomes[32] ?? "missing"
        for raw in Int64(0)...63 where !declaredStates.contains(raw) {
            if outcomes[raw] != rejectedOutcome {
                mismatches.append("state raw \(raw): \(outcomes[raw] ?? "missing"), expected raw 32's \(rejectedOutcome)")
            }
        }
        for (raw, expected) in Self.declaredOutcomes where outcomes[raw] != expected {
            mismatches.append("state raw \(raw): \(outcomes[raw] ?? "missing"), expected \(expected)")
        }
        #expect(mismatches.isEmpty,
                "state decode: \(mismatches.count) raws differ: \(mismatches.joined(separator: "; "))")
    }

    /// The expunge outcome of each declared state raw, for a normal target under
    /// a secret ceiling. Raw 3 (accepted) is refused by the S-3 rule before the
    /// gate runs. Raws 0-2, 16-19 and 32 are tombstoned. Raw 33 is already
    /// tombstoned, so it skips the S-3 check and the gate refuses the
    /// tombstone-to-tombstone transition. Each refusal leaves the row unchanged.
    static let declaredOutcomes: [Int64: String] = [
        0: "tombstoned, row changed",
        1: "tombstoned, row changed",
        2: "tombstoned, row changed",
        3: "refused S-3, row unchanged",
        16: "tombstoned, row changed",
        17: "tombstoned, row changed",
        18: "tombstoned, row changed",
        19: "tombstoned, row changed",
        32: "tombstoned, row changed",
        33: "refused by the gate, row unchanged",
    ]
}
