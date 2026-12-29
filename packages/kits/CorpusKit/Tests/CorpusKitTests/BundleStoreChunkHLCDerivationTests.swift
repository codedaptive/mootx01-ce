import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import PersistenceKitSQLite
import SQLite3

/// The chunk HLC derivation is pure arithmetic over its arguments: no storage, no
/// scratch directory.
@Suite("BundleStore chunk HLC derivation")
struct BundleStoreChunkHLCDerivationTests {

    @Test func deriveChunkHLCSaturatesNonFiniteAndOutOfRangeDates() {
        let packed: UInt64 = 72_065_953_408_494_592
        let created = Date(timeIntervalSince1970: 1_762_300_800.250)
        let cap = Date(timeIntervalSince1970: 1_762_300_900)
        let cases: [(Date, Date, Int64)] = [
            (created, Date(timeIntervalSince1970: .nan), .min),
            (created, Date(timeIntervalSince1970: .infinity), 1_762_300_800_000),
            (Date(timeIntervalSince1970: .infinity), cap, 1_762_300_900_000),
            (created, Date(timeIntervalSince1970: -.infinity), .min),
            (created, Date(timeIntervalSince1970: -1e20), .min),
            (created, Date(timeIntervalSince1970: 1e20), 1_762_300_800_000)
        ]
        for (createdAt, now, physical) in cases {
            #expect(BundleStore.deriveChunkHLC(packed: packed, createdAt: createdAt, now: now)
                    == HLC(physicalTime: physical, logicalCount: 7, nodeID: 1))
        }
    }

    @Test func deriveChunkHLCRoundsCreatedAtToNearest() {
        let stamp = BundleStore.deriveChunkHLC(
            packed: 72_065_953_408_494_592,
            createdAt: Date(timeIntervalSince1970: 2_312_056_613.888 + 0.00075),
            now: Date(timeIntervalSince1970: 2_861_812_428))
        #expect(stamp == HLC(physicalTime: 2_861_812_427_776, logicalCount: 7, nodeID: 1))
    }

    @Test func deriveChunkHLCReadsWholeMillisecondNowExactly() {
        let instants: [Int64] = [
            2_147_493_955_845, 2_160_381_925_773, 2_173_272_895_694,
            2_186_163_865_615, 2_199_015_835_627, 2_199_023_255_548,
            2_199_023_255_549, 1_762_300_800_001, 1_762_300_900_000
        ]
        for instant in instants {
            let stamp = BundleStore.deriveChunkHLC(
                packed: 72_058_256_827_100_165,
                createdAt: Date(timeIntervalSince1970: Double(2_861_812_427_781) / 1000),
                now: Date(timeIntervalSince1970: Double(instant) / 1000))
            #expect(stamp == HLC(physicalTime: instant, logicalCount: 0, nodeID: 1), "now_ms=\(instant)")
        }
    }

    @Test func deriveChunkHLCFloorsFractionalNow() {
        let instants: [Int64] = [1_762_300_800_000, 2_199_023_255_548]
        for instant in instants {
            let stamp = BundleStore.deriveChunkHLC(
                packed: 72_058_256_827_100_165,
                createdAt: Date(timeIntervalSince1970: Double(2_861_812_427_781) / 1000),
                now: Date(timeIntervalSince1970: Double(instant) / 1000 + 0.0009996))
            #expect(stamp == HLC(physicalTime: instant, logicalCount: 0, nodeID: 1), "now_ms=\(instant) + 0.9996 ms")
        }
    }
}
