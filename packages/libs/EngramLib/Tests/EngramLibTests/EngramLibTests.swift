// EngramLibTests.swift
//
// swift-testing suite for the EngramLib-type API: distance,
// distances, findNearest, findWithin, jaccardSimilarities and union.
// Session coverage lives in EngramLib+SessionTests.swift and the chest
// placement key in ChestPlacementTests.swift and MortonKeyTests.swift
// (extensions of this suite). Match-type coverage lives in the peer
// suite MatchTests.swift.

import Testing
import SubstrateTypes
@testable import EngramLib

@Suite("EngramLib API")
struct EngramLibTests {

    // MARK: - Distance

    @Test("identical engrams are distance 0")
    func distanceIdentical() {
        let a = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
        #expect(EngramLib.distance(a, a) == 0)
    }

    @Test("bit-inverse engrams are distance 256")
    func distanceInverse() {
        let a = Engram.zero
        let b = Engram(blocks: .max, .max, .max, .max)
        #expect(EngramLib.distance(a, b) == 256)
    }

    @Test("known bit pattern yields known distance")
    func distanceKnown() {
        let a = Engram(blocks: 0, 0, 0, 0)
        let b = Engram(blocks: 0b1011, 0, 0, 0)
        #expect(EngramLib.distance(a, b) == 3)
    }

    @Test("distances over empty candidates is empty")
    func distancesEmpty() {
        let probe = Engram.zero
        #expect(EngramLib.distances(probe: probe, candidates: []) == [])
    }

    @Test("batch distances match per-pair distances")
    func distancesBatchMatchesPair() {
        let probe = Engram(blocks: 0xAAAA_AAAA, 0, 0, 0)
        let estate = (0..<10).map { i in
            Engram(blocks: UInt64(i) &* 0xDEAD, UInt64(i), 0, 0)
        }
        let batch = EngramLib.distances(probe: probe, candidates: estate)
        for i in 0..<estate.count {
            #expect(batch[i] == EngramLib.distance(probe, estate[i]))
        }
    }

    // MARK: - Nearest neighbor

    @Test("findNearest over empty candidates is empty")
    func findNearestEmpty() {
        let probe = Engram.zero
        #expect(EngramLib.findNearest(probe: probe, in: [], k: 5) == [])
    }

    @Test("findNearest with k <= 0 is empty")
    func findNearestKZeroOrNegative() {
        let probe = Engram.zero
        let estate = [Engram(blocks: 1, 0, 0, 0)]
        #expect(EngramLib.findNearest(probe: probe, in: estate, k: 0) == [])
        #expect(EngramLib.findNearest(probe: probe, in: estate, k: -1) == [])
    }

    @Test("k greater than n returns all candidates")
    func findNearestKGreaterThanN() {
        let probe = Engram.zero
        let estate = [
            Engram(blocks: 1, 0, 0, 0),
            Engram(blocks: 3, 0, 0, 0),
        ]
        let result = EngramLib.findNearest(probe: probe, in: estate, k: 10)
        #expect(result == [Match(index: 0, distance: 1), Match(index: 1, distance: 2)])
    }

    @Test("findNearest orders by ascending distance")
    func findNearestOrdering() {
        let probe = Engram.zero
        let estate = [
            Engram(blocks: 0b1111, 0, 0, 0),
            Engram(blocks: 0b1,    0, 0, 0),
            Engram(blocks: 0b111,  0, 0, 0),
            Engram(blocks: 0b11,   0, 0, 0),
        ]
        let result = EngramLib.findNearest(probe: probe, in: estate, k: 3)
        #expect(result.map { $0.index } == [1, 3, 2])
        #expect(result.map { $0.distance } == [1, 2, 3])
    }

    @Test("findNearest breaks distance ties by ascending index")
    func findNearestTieBreakByIndex() {
        let probe = Engram.zero
        let estate = [
            Engram(blocks: 0b1,   0, 0, 0),
            Engram(blocks: 0b10,  0, 0, 0),
            Engram(blocks: 0b100, 0, 0, 0),
        ]
        let result = EngramLib.findNearest(probe: probe, in: estate, k: 3)
        #expect(result.map { $0.index } == [0, 1, 2])
    }

    @Test("findNearest single returns the closest match")
    func findNearestSingle() {
        let probe = Engram.zero
        let estate = [
            Engram(blocks: 0b111, 0, 0, 0),
            Engram(blocks: 0b1,   0, 0, 0),
        ]
        let match = EngramLib.findNearest(probe: probe, in: estate)
        #expect(match?.index == 1)
        #expect(match?.distance == 1)
    }

    @Test("findNearest single over empty candidates is nil")
    func findNearestSingleEmpty() {
        #expect(EngramLib.findNearest(probe: Engram.zero, in: []) == nil)
    }

    // MARK: - Filtering

    @Test("findWithin returns candidates inside the radius, ordered")
    func findWithin() {
        let probe = Engram.zero
        let estate = [
            Engram(blocks: 0b1,    0, 0, 0),
            Engram(blocks: 0b1111, 0, 0, 0),
            Engram(blocks: 0b11,   0, 0, 0),
        ]
        let result = EngramLib.findWithin(probe: probe, in: estate, maxDistance: 2)
        #expect(result.map { $0.index } == [0, 2])
        #expect(result.map { $0.distance } == [1, 2])
    }

    @Test("findWithin breaks distance ties by ascending index")
    func findWithinTieBreakByIndex() {
        let estate = [
            Engram(blocks: 0b1111, 0, 0, 0),
            Engram(blocks: 0b10, 0, 0, 0),
            Engram(blocks: 0b1, 0, 0, 0),
            Engram(blocks: 0b100, 0, 0, 0),
            Engram(blocks: 0b11, 0, 0, 0),
        ]
        let result = EngramLib.findWithin(probe: .zero, in: estate, maxDistance: 2)
        #expect(result.map { $0.index } == [1, 2, 3, 4])
        #expect(result.map { $0.distance } == [1, 1, 1, 2])
    }

    @Test("findWithin over empty candidates is empty")
    func findWithinEmpty() {
        #expect(
            EngramLib.findWithin(probe: Engram.zero,
                                 in: [], maxDistance: 10) == [])
    }

    @Test("findWithin with negative maxDistance is empty")
    func findWithinNegativeMax() {
        // A negative maxDistance returns no matches: the guard in findWithin
        // (maxDistance >= 0) rejects it before any distance is computed.
        let probe = Engram.zero
        let estate = [Engram(blocks: 1, 0, 0, 0)]
        #expect(
            EngramLib.findWithin(probe: probe, in: estate, maxDistance: -1) == [])
    }

    // MARK: - Aggregation

    @Test("union of no engrams is the zero engram")
    func unionEmpty() {
        #expect(EngramLib.union([]) == Engram.zero)
    }

    @Test("pairwise union ORs the bits")
    func unionTwo() {
        let a = Engram(blocks: 0b1010, 0, 0, 0)
        let b = Engram(blocks: 0b0101, 0, 0, 0)
        let result = EngramLib.union(a, b)
        #expect(result.block0 == 0b1111)

        // Distinct bits in every block expose dropped or mixed-up blocks.
        #expect(EngramLib.union(Engram(blocks: 1, 2, 4, 8),
                                Engram(blocks: 16, 32, 64, 128))
                == Engram(blocks: 17, 34, 68, 136))
    }

    @Test("union over many engrams ORs all bits")
    func unionMany() {
        let engrams = [
            Engram(blocks: 0b0001, 0, 0, 0),
            Engram(blocks: 0b0010, 0, 0, 0),
            Engram(blocks: 0b0100, 0, 0, 0),
            Engram(blocks: 0b1000, 0, 0, 0),
        ]
        #expect(EngramLib.union(engrams).block0 == 0b1111)
    }

    // MARK: - Jaccard similarity (SubstrateTypes.Jaccard; the batch path skips the kernel)

    @Test("jaccard: identical non-empty engrams are 1.0")
    func jaccardIdentical() {
        let a = Engram(blocks: 0b1011, 0, 0, UInt64.max)
        #expect(EngramLib.jaccardSimilarities(probe: a, candidates: [a]) == [1.0])
    }

    @Test("jaccard: disjoint engrams are 0.0")
    func jaccardDisjoint() {
        let x = Engram(blocks: 0b1011, 0, 0, 0)
        let y = Engram(blocks: 0b0100, 0, 1, 0)
        #expect(EngramLib.jaccardSimilarities(probe: x, candidates: [y]) == [0.0])
    }

    @Test("jaccard: one shared bit out of a three-bit union is 1/3")
    func jaccardOneThird() {
        // Intersection {bit 1} has 1 bit; union {bits 0, 1, 2} has 3 bits.
        let x = Engram(blocks: 0b011, 0, 0, 0)
        let y = Engram(blocks: 0b110, 0, 0, 0)
        #expect(EngramLib.jaccardSimilarities(probe: x, candidates: [y]) == [1.0 / 3.0])
    }

    @Test("jaccard: two all-zero engrams are 0.0, not 1.0 (empty-union convention)")
    func jaccardEmptyUnion() {
        #expect(EngramLib.jaccardSimilarities(probe: Engram.zero, candidates: [Engram.zero]) == [0.0])
    }

    @Test("jaccard: empty candidates give an empty result")
    func jaccardEmptyCandidates() {
        let x = Engram(blocks: 0b1, 0, 0, 0)
        #expect(EngramLib.jaccardSimilarities(probe: x, candidates: []) == [])
    }

    @Test("jaccard: results come back in candidate order")
    func jaccardCandidateOrder() {
        let x = Engram(blocks: 0b011, 0, 0, 0)
        let y = Engram(blocks: 0b110, 0, 0, 0)
        let disjoint = Engram(blocks: 0b1000, 0, 0, 0)
        #expect(EngramLib.jaccardSimilarities(probe: x, candidates: [x, disjoint, y])
                == [1.0, 0.0, 1.0 / 3.0])
    }

    @Test("jaccard: batch result equals the per-pair SubstrateTypes similarity")
    func jaccardBatchMatchesPair() {
        let probe = Engram(blocks: 0xDEAD_BEEF, 0x00FF_00FF, 0, 0x8000_0000_0000_0001)
        let candidates = [
            Engram(blocks: 0b0110, 0, 0, 0),
            Engram.zero,
            Engram(blocks: .max, .max, .max, .max),
            Engram(blocks: 0xF0F0, 0x0F0F, 1, 2),
            Engram(blocks: 0b1, 0, 0, 0x8000_0000_0000_0001),
        ]
        let batch = EngramLib.jaccardSimilarities(probe: probe, candidates: candidates)
        #expect(batch.count == candidates.count)
        for i in 0..<candidates.count {
            #expect(batch[i] == Jaccard.similarity(probe, candidates[i]))
        }
    }
}
