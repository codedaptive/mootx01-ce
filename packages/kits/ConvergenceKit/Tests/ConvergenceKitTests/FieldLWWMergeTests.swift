// FieldLWWMergeTests.swift
//
// Tests for FieldLWWMerge column merge.
//
// Covers:
//   - Disjoint columns: both survive the merge
//   - Same column: newest HLC wins
//   - Row-grain fallback when there are no per-column HLCs
//   - Commutativity property test: apply A then B equals B then A
//
// The tombstone matrix is in FieldLWWTombstoneTests.swift, ColumnHLCMap tests
// are in ColumnHLCMapTests.swift, PackedHLC ordering is in
// PackedHLCOrderingTests.swift.

import Testing
import ConvergenceKit
import PersistenceKit

// MARK: - FieldLWWMerge

@Suite("FieldLWWMerge — column merge logic")
struct FieldLWWMergeTests {

    // MARK: Disjoint columns

    @Test("disjoint columns: all incoming applied when no local HLCs")
    func disjointNoLocal() {
        let incoming: [String: TypedValue] = [
            "title": .text("hello"),
            "score": .int(42),
        ]
        let incomingColumnHLCs = ColumnHLCMap.stampAll(keys: incoming.keys, hlc: hlc(physical: 100))
        let (apply, updated) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: incomingColumnHLCs,
            incomingRowHLC: hlc(physical: 100),
            localColumnHLCs: ColumnHLCMap()
        )
        #expect(apply["title"] == .text("hello"))
        #expect(apply["score"] == .int(42))
        #expect(updated.entries["title"] == hlc(physical: 100))
        #expect(updated.entries["score"] == hlc(physical: 100))
    }

    @Test("disjoint columns: both survive merge with different local HLCs")
    func disjointBothSurvive() {
        // Local has "title" at T=50; incoming adds "body" at T=100
        let incoming: [String: TypedValue] = ["body": .text("new body")]
        let incomingColHLCs = ColumnHLCMap(entries: ["body": hlc(physical: 100)])
        let localColHLCs = ColumnHLCMap(entries: ["title": hlc(physical: 50)])

        let (apply, updated) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: incomingColHLCs,
            incomingRowHLC: hlc(physical: 100),
            localColumnHLCs: localColHLCs
        )
        // "body" is applied (no local HLC for it)
        #expect(apply["body"] == .text("new body"))
        // "title" is not in incomingValues so not touched
        #expect(apply["title"] == nil)
        #expect(updated.entries["body"]  == hlc(physical: 100))
        #expect(updated.entries["title"] == hlc(physical: 50))
    }

    // MARK: Same column — newest wins

    @Test("same column: incoming newer → applied")
    func sameColumnIncomingNewer() {
        let incoming: [String: TypedValue] = ["score": .int(99)]
        let incomingColHLCs = ColumnHLCMap(entries: ["score": hlc(physical: 200)])
        let localColHLCs    = ColumnHLCMap(entries: ["score": hlc(physical: 100)])

        let (apply, updated) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: incomingColHLCs,
            incomingRowHLC: hlc(physical: 200),
            localColumnHLCs: localColHLCs
        )
        #expect(apply["score"] == .int(99))
        #expect(updated.entries["score"] == hlc(physical: 200))
    }

    @Test("same column: local newer → incoming rejected")
    func sameColumnLocalNewer() {
        let incoming: [String: TypedValue] = ["score": .int(1)]
        let incomingColHLCs = ColumnHLCMap(entries: ["score": hlc(physical: 50)])
        let localColHLCs    = ColumnHLCMap(entries: ["score": hlc(physical: 200)])

        let (apply, updated) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: incomingColHLCs,
            incomingRowHLC: hlc(physical: 50),
            localColumnHLCs: localColHLCs
        )
        #expect(apply["score"] == nil, "local is newer; incoming must be rejected")
        // Local HLC unchanged (incoming was lower so updatedEntries keeps local)
        #expect(updated.entries["score"] == hlc(physical: 200))
    }

    @Test("same column: tie (equal HLC) → incoming applied (>= semantics)")
    func sameColumnTieIncomingApplied() {
        let h = hlc(physical: 100, logical: 5, node: 3)
        let incoming: [String: TypedValue] = ["note": .text("tie")]
        let incomingColHLCs = ColumnHLCMap(entries: ["note": h])
        let localColHLCs    = ColumnHLCMap(entries: ["note": h])

        let (apply, _) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: incomingColHLCs,
            incomingRowHLC: h,
            localColumnHLCs: localColHLCs
        )
        #expect(apply["note"] == .text("tie"), "tie → incoming wins (>= semantics)")
    }

    // MARK: Backward-compat: no per-column HLCs → row-grain fallback

    @Test("no per-column HLCs: row-grain fallback applied when newer than local")
    func rowGrainFallbackNewer() {
        let incoming: [String: TypedValue] = ["col": .text("v2")]
        let localColHLCs = ColumnHLCMap(entries: ["col": hlc(physical: 100)])

        let (apply, _) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: nil, // no per-column HLCs
            incomingRowHLC: hlc(physical: 200), // row-grain is newer
            localColumnHLCs: localColHLCs
        )
        #expect(apply["col"] == .text("v2"))
    }

    @Test("no per-column HLCs: row-grain fallback rejected when older than local")
    func rowGrainFallbackOlder() {
        let incoming: [String: TypedValue] = ["col": .text("old")]
        let localColHLCs = ColumnHLCMap(entries: ["col": hlc(physical: 500)])

        let (apply, _) = FieldLWWMerge.merge(
            incomingValues: incoming,
            incomingColumnHLCs: nil,
            incomingRowHLC: hlc(physical: 100), // row-grain is older
            localColumnHLCs: localColHLCs
        )
        #expect(apply["col"] == nil)
    }

    // MARK: Commutativity property test

    // Apply record A then B, or B then A: final state per column must match.
    // We simulate sequential application by running merge twice.
    @Test("commutativity: merge(A then B) == merge(B then A)")
    func mergeCommutativity() {
        // Two records with overlapping columns, each newer on one.
        let valuesA: [String: TypedValue] = ["title": .text("A"), "score": .int(10)]
        let colHLCsA = ColumnHLCMap(entries: [
            "title": hlc(physical: 300),
            "score": hlc(physical: 100),
        ])

        let valuesB: [String: TypedValue] = ["title": .text("B"), "body": .text("hello")]
        let colHLCsB = ColumnHLCMap(entries: [
            "title": hlc(physical: 200),
            "body":  hlc(physical: 400),
        ])

        // Path 1: apply A first, then B
        var localHLCs = ColumnHLCMap()
        let (applyA, afterA) = FieldLWWMerge.merge(
            incomingValues: valuesA,
            incomingColumnHLCs: colHLCsA,
            incomingRowHLC: hlc(physical: 300),
            localColumnHLCs: localHLCs
        )
        localHLCs = afterA
        // "apply A" results:
        _ = applyA

        let (_, afterAB) = FieldLWWMerge.merge(
            incomingValues: valuesB,
            incomingColumnHLCs: colHLCsB,
            incomingRowHLC: hlc(physical: 400),
            localColumnHLCs: localHLCs
        )

        // Path 2: apply B first, then A
        localHLCs = ColumnHLCMap()
        let (_, afterB) = FieldLWWMerge.merge(
            incomingValues: valuesB,
            incomingColumnHLCs: colHLCsB,
            incomingRowHLC: hlc(physical: 400),
            localColumnHLCs: localHLCs
        )
        localHLCs = afterB

        let (_, afterBA) = FieldLWWMerge.merge(
            incomingValues: valuesA,
            incomingColumnHLCs: colHLCsA,
            incomingRowHLC: hlc(physical: 300),
            localColumnHLCs: localHLCs
        )

        // Final column HLC maps must be identical
        #expect(afterAB == afterBA, "final column HLC maps must converge regardless of apply order")

        // Final HLC per column must reflect the winner:
        // title: A(300) > B(200) → A wins
        // score: A(100), not in B → A's
        // body:  B(400), not in A → B's
        #expect(afterAB.entries["title"] == hlc(physical: 300))
        #expect(afterAB.entries["score"] == hlc(physical: 100))
        #expect(afterAB.entries["body"]  == hlc(physical: 400))
    }
}
