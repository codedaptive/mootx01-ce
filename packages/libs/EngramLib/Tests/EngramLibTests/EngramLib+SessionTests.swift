// EngramLib+SessionTests.swift
//
// Covers EngramLib.Session against the stateless API.

import Testing
import SubstrateTypes
@testable import EngramLib

extension EngramLibTests {

    // MARK: - Session

    @Test("session results match the stateless API")
    func sessionMatchesStateless() {
        let probe = Engram(blocks: 0xDEAD_BEEF, 0, 0, 0)
        let estate = (0..<100).map { i in
            Engram(blocks: UInt64(i) &* 0xABCD, UInt64(i), 0, 0)
        }
        let stateless = EngramLib.findNearest(probe: probe, in: estate, k: 10)
        let session = EngramLib.session()
        let stateful = session.findNearest(probe: probe, in: estate, k: 10)
        #expect(stateless == stateful)
    }

    @Test("session matches the stateless API for distance, distances, findWithin and union")
    func sessionEqualsStaticForEveryOperation() {
        let probe = Engram.zero
        let estate = (0..<20).map { i in
            Engram(blocks: UInt64(i), 0, 0, 0)
        }
        let session = EngramLib.session()
        for i in [0, 1, 7, 19] {
            #expect(session.distance(probe, estate[i]) == EngramLib.distance(probe, estate[i]))
            #expect(session.distance(estate[i], estate[19 - i]) == EngramLib.distance(estate[i], estate[19 - i]))
        }
        #expect(session.distances(probe: probe, candidates: estate)
                == EngramLib.distances(probe: probe, candidates: estate))
        let matches = EngramLib.findWithin(probe: probe, in: estate, maxDistance: 1)
        #expect(matches.map { $0.index } == [0, 1, 2, 4, 8, 16])
        #expect(session.findWithin(probe: probe, in: estate, maxDistance: 1) == matches)
        #expect(EngramLib.findWithin(probe: probe, in: estate, maxDistance: -1).isEmpty)
        #expect(session.findWithin(probe: probe, in: estate, maxDistance: -1).isEmpty)
        #expect(session.union(estate) == EngramLib.union(estate))
        #expect(session.union([]) == EngramLib.union([]))
    }
}
