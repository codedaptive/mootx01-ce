import Testing
@testable import EngramLib

@Suite("findNearest with Int.max")
struct FindNearestLargeKTests {
    @Test("findNearest returns all candidates when k is Int.max")
    func findNearestKMaxReturnsAllCandidates() {
        let probe = Engram(blocks: 0, 0, 0, 0)
        let candidates = [
            Engram(blocks: 0b111, 0, 0, 0),
            Engram(blocks: 0b1, 0, 0, 0),
            Engram(blocks: 0b11, 0, 0, 0),
        ]
        let result = EngramLib.findNearest(probe: probe, in: candidates, k: Int.max)
        #expect(result.count == 3)
        #expect(result.map { $0.index } == [1, 2, 0])
        #expect(result.map { $0.distance } == [1, 2, 3])
    }

    @Test("session findNearest returns all candidates when k is Int.max")
    func sessionFindNearestKMaxReturnsAllCandidates() {
        let probe = Engram(blocks: 0, 0, 0, 0)
        let candidates = [
            Engram(blocks: 0b111, 0, 0, 0),
            Engram(blocks: 0b1, 0, 0, 0),
            Engram(blocks: 0b11, 0, 0, 0),
        ]
        let result = EngramLib.session().findNearest(probe: probe, in: candidates, k: Int.max)
        #expect(result.count == 3)
        #expect(result.map { $0.index } == [1, 2, 0])
        #expect(result.map { $0.distance } == [1, 2, 3])
    }
}
