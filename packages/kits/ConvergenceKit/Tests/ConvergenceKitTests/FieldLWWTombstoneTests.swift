import Testing
import ConvergenceKit

// MARK: - FieldLWWMerge.tombstoneWins

@Suite("FieldLWWMerge.tombstoneWins — edit-beats-delete")
struct FieldLWWTombstoneTests {

    @Test("empty local map → tombstone wins")
    func emptyLocalMap() {
        let wins = FieldLWWMerge.tombstoneWins(
            tombstoneHLC: hlc(physical: 0),
            localColumnHLCs: ColumnHLCMap()
        )
        #expect(wins == true)
    }

    @Test("tombstone HLC >= all local column HLCs → tombstone wins")
    func tombstoneGeAllLocalHLCs() {
        let localColHLCs = ColumnHLCMap(entries: [
            "title": hlc(physical: 100),
            "body":  hlc(physical: 150),
        ])
        // tombstone at T=200 beats both
        let wins = FieldLWWMerge.tombstoneWins(
            tombstoneHLC: hlc(physical: 200),
            localColumnHLCs: localColHLCs
        )
        #expect(wins == true)
    }

    @Test("tombstone HLC == all local column HLCs → tombstone wins (tie)")
    func tombstoneEqualsAllLocalHLCs() {
        let h = hlc(physical: 100)
        let localColHLCs = ColumnHLCMap(entries: [
            "col1": h,
            "col2": h,
        ])
        let wins = FieldLWWMerge.tombstoneWins(
            tombstoneHLC: h,
            localColumnHLCs: localColHLCs
        )
        #expect(wins == true, "tie: tombstone uses >= so it wins")
    }

    @Test("one local column HLC > tombstone HLC → edit beats delete")
    func oneColumnBeatsTombstone() {
        let localColHLCs = ColumnHLCMap(entries: [
            "title": hlc(physical: 100),
            "body":  hlc(physical: 500), // newer than tombstone
        ])
        let wins = FieldLWWMerge.tombstoneWins(
            tombstoneHLC: hlc(physical: 300),
            localColumnHLCs: localColHLCs
        )
        #expect(wins == false, "body was edited after delete; row must survive")
    }

    @Test("all local columns older than tombstone → tombstone wins")
    func allColumnsOlderThanTombstone() {
        let localColHLCs = ColumnHLCMap(entries: [
            "c1": hlc(physical: 10),
            "c2": hlc(physical: 20),
            "c3": hlc(physical: 30),
        ])
        let wins = FieldLWWMerge.tombstoneWins(
            tombstoneHLC: hlc(physical: 100),
            localColumnHLCs: localColHLCs
        )
        #expect(wins == true)
    }

    // Tombstone matrix: test all combinations of one-column scenarios
    @Test("tombstone matrix: 3×3 combinations of older / equal / newer")
    func tombstoneMatrix() {
        let tBase = hlc(physical: 100)

        // (localHLC, expected tombstone result)
        let cases: [(PackedHLC, Bool)] = [
            (hlc(physical: 50),  true),   // local older  → tombstone wins
            (hlc(physical: 100), true),   // local equal  → tombstone wins (tie → >=)
            (hlc(physical: 150), false),  // local newer  → edit beats delete
        ]

        for (localHLC, expected) in cases {
            let result = FieldLWWMerge.tombstoneWins(
                tombstoneHLC: tBase,
                localColumnHLCs: ColumnHLCMap(entries: ["col": localHLC])
            )
            #expect(result == expected,
                    "tombstone=\(tBase) local=\(localHLC): expected \(expected) got \(result)")
        }
    }
}
