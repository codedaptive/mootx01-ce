import Testing
import Foundation
import ConvergenceKit

// MARK: - ColumnHLCMap

@Suite("ColumnHLCMap — map operations")
struct ColumnHLCMapTests {

    @Test("stampAll: every key maps to the given HLC")
    func stampAll() {
        let h = hlc(physical: 50)
        let map = ColumnHLCMap.stampAll(keys: ["title", "body", "score"], hlc: h)
        #expect(map.entries["title"] == h)
        #expect(map.entries["body"]  == h)
        #expect(map.entries["score"] == h)
        #expect(map.entries.count == 3)
    }

    @Test("stampAll: empty keys → empty map")
    func stampAllEmpty() {
        let map = ColumnHLCMap.stampAll(keys: [], hlc: hlc(physical: 10))
        #expect(map.isEmpty)
    }

    @Test("merge: disjoint columns — all survive")
    func mergeDisjoint() {
        let a = ColumnHLCMap(entries: ["title": hlc(physical: 100)])
        let b = ColumnHLCMap(entries: ["body":  hlc(physical: 200)])
        let merged = a.merge(with: b)
        #expect(merged.entries["title"] == hlc(physical: 100))
        #expect(merged.entries["body"]  == hlc(physical: 200))
        #expect(merged.entries.count == 2)
    }

    @Test("merge: same column — highest HLC wins")
    func mergeSameColumnHighest() {
        let a = ColumnHLCMap(entries: ["title": hlc(physical: 100)])
        let b = ColumnHLCMap(entries: ["title": hlc(physical: 200)])
        let merged = a.merge(with: b)
        #expect(merged.entries["title"] == hlc(physical: 200))
    }

    @Test("merge: same column — lower HLC does not overwrite higher")
    func mergeSameColumnLowerLoses() {
        let a = ColumnHLCMap(entries: ["score": hlc(physical: 500)])
        let b = ColumnHLCMap(entries: ["score": hlc(physical: 100)])
        let merged = a.merge(with: b)
        #expect(merged.entries["score"] == hlc(physical: 500))
    }

    // COMMUTATIVITY PROPERTY TEST (spec mandated)
    //
    // ColumnHLCMap.merge is commutative: for any two maps A and B,
    // A.merge(with: B) == B.merge(with: A).
    //
    // Proof: merge picks max(hlcA, hlcB) per column. max is commutative.
    // We test with a fixed set of representative inputs covering disjoint,
    // overlapping-lower, overlapping-higher, and tie cases.
    @Test("merge commutativity: A.merge(B) == B.merge(A)")
    func mergeCommutativity() {
        let cases: [(ColumnHLCMap, ColumnHLCMap)] = [
            // Disjoint
            (
                ColumnHLCMap(entries: ["c1": hlc(physical: 100)]),
                ColumnHLCMap(entries: ["c2": hlc(physical: 200)])
            ),
            // A wins on col1, B wins on col2
            (
                ColumnHLCMap(entries: ["c1": hlc(physical: 300), "c2": hlc(physical: 10)]),
                ColumnHLCMap(entries: ["c1": hlc(physical: 100), "c2": hlc(physical: 500)])
            ),
            // Tie on col1
            (
                ColumnHLCMap(entries: ["c1": hlc(physical: 100, logical: 5, node: 2)]),
                ColumnHLCMap(entries: ["c1": hlc(physical: 100, logical: 5, node: 2)])
            ),
            // Empty vs non-empty
            (
                ColumnHLCMap(),
                ColumnHLCMap(entries: ["c1": hlc(physical: 999)])
            ),
            // Multiple overlapping columns + disjoint
            (
                ColumnHLCMap(entries: [
                    "c1": hlc(physical: 100),
                    "c2": hlc(physical: 200),
                    "c3": hlc(physical: 50),
                ]),
                ColumnHLCMap(entries: [
                    "c1": hlc(physical: 99),
                    "c2": hlc(physical: 201),
                    "c4": hlc(physical: 1000),
                ])
            ),
        ]

        for (a, b) in cases {
            let ab = a.merge(with: b)
            let ba = b.merge(with: a)
            #expect(ab == ba, "commutativity failed for maps \(a) and \(b)")
        }
    }

    @Test("Codable round-trip through JSON")
    func codableRoundTrip() throws {
        let map = ColumnHLCMap(entries: [
            "title": hlc(physical: 1_000_000, logical: 3, node: 5),
            "body":  hlc(physical: 2_000_000, logical: 0, node: 1),
        ])
        let data = try JSONEncoder().encode(map)
        let decoded = try JSONDecoder().decode(ColumnHLCMap.self, from: data)
        #expect(decoded == map)
    }

    @Test("JSON shape has entries key at root")
    func jsonShape() throws {
        let map = ColumnHLCMap(entries: ["col": hlc(physical: 42)])
        let data = try JSONEncoder().encode(map)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        #expect(json?["entries"] != nil, "top-level key must be 'entries'")
        let entries = json?["entries"] as? [String: Any]
        #expect(entries?["col"] != nil)
    }
}
