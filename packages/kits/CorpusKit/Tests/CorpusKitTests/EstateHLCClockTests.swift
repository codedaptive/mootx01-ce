import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import CorpusKit

@Suite("Estate HLC clock", .serialized, .scratchDirectory)
struct EstateHLCClockTests {
    @Test func canonicalVectors() async throws {
        let vectors = try ClockVectors.load()
        for item in vectors.cases {
            let clock = EstateHLCClock()
            // The production seed state machine. A stored seed is used exactly as
            // stored; an unset seed starts a fresh generator at the first stamp.
            clock.seed(item.seed.map { HLC(physicalTime: $0.physical, logicalCount: $0.logical, nodeID: 1) })
            for emptyNow in item.empty_calls ?? [] {
                #expect(try clock.chunkStamps(count: 0, now: emptyNow).isEmpty, "\(item.name)")
            }
            if item.expected_refusal != nil {
                // The first send raises counterExhausted and commits nothing, so the
                // identical call raises it again.
                let now = item.sends?.first ?? 0
                expectCounterExhausted(clock, now: now, label: item.name)
                expectCounterExhausted(clock, now: now, label: item.name)
                continue
            }
            let stamps: [HLC]
            if let repeated = item.send_repeat {
                // Exercise the holder directly: writing 65,538 SQLite rows would
                // measure persistence rather than the packed-domain carry boundary.
                stamps = try clock.chunkStamps(count: repeated.count, now: repeated.now)
            } else {
                stamps = try (item.sends ?? []).flatMap { try clock.chunkStamps(count: 1, now: $0) }
            }
            let triples = stamps.map { [$0.physicalTime, Int64($0.logicalCount), Int64($0.nodeID)] }
            if let expected = item.expected { #expect(triples == expected, "\(item.name)") }
            if let tail = item.expected_tail { #expect(Array(triples.suffix(tail.count)) == tail, "\(item.name)") }
            if item.all_packed_distinct == true { #expect(Set(stamps.map(\.packed)).count == stamps.count) }
        }
    }

    /// Pure-function vectors for the seed selection rule (the shared
    /// `seed_selection` section, run by both ports).
    @Test func seedSelectionVectors() throws {
        let vectors = try ClockVectors.load()
        for item in vectors.seed_selection {
            let picked = selectChunkSeed(item.rows)
            #expect(picked.map { [$0.physical, Int64($0.logical)] } == item.expected.map { [$0.physical, Int64($0.logical)] }, "\(item.name)")
        }
    }

    /// Physical time exhausted at the carry is a typed error on the estate path, and
    /// the failed call commits nothing: the clock keeps its prior state, so the next
    /// call stamps the fresh generator's first stamp. A committed generator at
    /// physical time Int64.max still refuses every later carry, because a monotone
    /// clock cannot run backwards.
    @Test func exhaustedPhysicalTimeThrowsAndLeavesClockUnchanged() throws {
        let clock = EstateHLCClock()
        clock.seed(nil)
        // 65,536 stamps fill logical 0...65535 at Int64.max; the 65,537th must
        // carry to physical Int64.max + 1, which does not exist.
        #expect(throws: CorpusKitError.counterExhausted) {
            try clock.chunkStamps(count: 65_537, now: Int64.max)
        }
        #expect(try clock.chunkStamps(count: 1, now: 1000) == [HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)])
    }

    /// The seam refuses a stamp that has no representable successor, and the caller's
    /// generator keeps its state.
    @Test func sendPackedHLCRefusesAtTheTopAndKeepsTheGenerator() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max)
        let before = generator.currentTime()
        #expect(throws: CorpusKitError.counterExhausted) {
            _ = try sendPackedHLC(&generator, now: 1000)
        }
        #expect(generator.currentTime() == before)
    }

    /// The generator's own send carries at Int32.max and retains the new state.
    @Test func sendPackedHLCCarriesWhenTheGeneratorCounterIsAtInt32Max() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: 10, lastLogical: Int32.max)
        let carried = try sendPackedHLC(&generator, now: 0)
        #expect(carried == HLC(physicalTime: 11, logicalCount: 0, nodeID: 1))
        // The retained state is (11, 0): the next send at an earlier instant
        // continues the logical count from there.
        let next = try sendPackedHLC(&generator, now: 0)
        #expect(next == HLC(physicalTime: 11, logicalCount: 1, nodeID: 1))
    }

}
