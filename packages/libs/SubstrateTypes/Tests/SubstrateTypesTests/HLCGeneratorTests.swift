// HLCGeneratorTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HLCTests {

    @Test("send is monotonic within the same millisecond")
    func monotonicWithinSameMillisecond() throws {
        var g = HLCGenerator(nodeID: 7)
        let a = try g.send(now: 1000)
        let b = try g.send(now: 1000)
        let c = try g.send(now: 1000)
        #expect(a < b)
        #expect(b < c)
        #expect(a.physicalTime == 1000)
        #expect(b.physicalTime == 1000)
        #expect(c.physicalTime == 1000)
        #expect(a.logicalCount == 0)
        #expect(b.logicalCount == 1)
        #expect(c.logicalCount == 2)
    }

    @Test("physical advance resets the logical counter")
    func physicalAdvanceResetsLogical() throws {
        var g = HLCGenerator(nodeID: 7)
        _ = try g.send(now: 1000)
        _ = try g.send(now: 1000)
        let c = try g.send(now: 2000)
        #expect(c.physicalTime == 2000)
        #expect(c.logicalCount == 0)
    }

    @Test("receive advances past a higher remote timestamp")
    func receiveAdvancesPastRemote() throws {
        var g = HLCGenerator(nodeID: 7)
        _ = try g.send(now: 1000)
        let remote = HLC(physicalTime: 5000, logicalCount: 10, nodeID: 99)
        let t = try g.receive(remote: remote, now: 500)
        // Local wall (500) is behind both ours (1000) and remote (5000),
        // so maxPhysical = remote.physicalTime = 5000, logical = remote+1.
        #expect(t.physicalTime == 5000)
        #expect(t.logicalCount == 11)
        #expect(t.nodeID == 7)
    }

    @Test("causality is preserved across replicas (X → Y)")
    func causalityPreservedAcrossReplicas() throws {
        // Replica A sends X; replica B receives X then sends Y; HLC(X) < HLC(Y).
        var a = HLCGenerator(nodeID: 1)
        var b = HLCGenerator(nodeID: 2)
        let x = try a.send(now: 1000)
        _ = try b.receive(remote: x, now: 900)   // B's clock is slightly behind
        let y = try b.send(now: 900)
        #expect(x < y)
    }

    @Test func diagnosisVectorCarriesCounter() throws {
        var g = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: 0)
        let first = try g.send(now: 100)
        #expect(first == HLC(physicalTime: 100, logicalCount: 1, nodeID: 7))
        #expect(g.currentTime() == first)
        let remote = HLC(physicalTime: 100, logicalCount: Int32.max, nodeID: 8)
        let second = try g.receive(remote: remote, now: 100)
        #expect(second == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(second > first && second > remote)
        #expect(g.currentTime() == second)
        let third = try g.receive(remote: HLC(physicalTime: 100, logicalCount: 0, nodeID: 8), now: 100)
        #expect(third == HLC(physicalTime: 101, logicalCount: 1, nodeID: 7))
        #expect(third > second)
        #expect(g.currentTime() == third)
    }

    @Test func sendCarriesAtCounterMax() throws {
        var g = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: Int32.max)
        let previous = g.currentTime()
        let stamp = try g.send(now: 99)
        #expect(stamp == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(stamp > previous)
        #expect(g.currentTime() == stamp)
    }

    @Test func receiveBothAtMaxCarries() throws {
        var g = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: Int32.max)
        let previous = g.currentTime()
        let remote = HLC(physicalTime: 100, logicalCount: Int32.max, nodeID: 8)
        let stamp = try g.receive(remote: remote, now: 100)
        #expect(stamp == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(stamp > previous && stamp > remote)
        #expect(g.currentTime() == stamp)
    }

    /// Equal physical times: the stamp's counter is one past the larger of the
    /// two counters, whichever side holds it.
    @Test func receiveBothAtMaxTakesLargerCounter() throws {
        var remoteLarger = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: 3)
        let first = try remoteLarger.receive(remote: HLC(physicalTime: 100, logicalCount: 5, nodeID: 8), now: 50)
        #expect(first == HLC(physicalTime: 100, logicalCount: 6, nodeID: 7))
        #expect(remoteLarger.currentTime() == first)

        var localLarger = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: 5)
        let second = try localLarger.receive(remote: HLC(physicalTime: 100, logicalCount: 3, nodeID: 8), now: 50)
        #expect(second == HLC(physicalTime: 100, logicalCount: 6, nodeID: 7))
        #expect(localLarger.currentTime() == second)
    }

    @Test func receiveLocalAtMaxCarries() throws {
        var g = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: Int32.max)
        let previous = g.currentTime()
        let remote = HLC(physicalTime: 99, logicalCount: 4, nodeID: 8)
        let stamp = try g.receive(remote: remote, now: 100)
        #expect(stamp == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(stamp > previous && stamp > remote)
        #expect(g.currentTime() == stamp)
    }

    @Test func receiveRemoteAtMaxCarries() throws {
        var g = HLCGenerator(nodeID: 7, lastPhysical: 99, lastLogical: 4)
        let previous = g.currentTime()
        let remote = HLC(physicalTime: 100, logicalCount: Int32.max, nodeID: 8)
        let stamp = try g.receive(remote: remote, now: 100)
        #expect(stamp == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(stamp > previous && stamp > remote)
        #expect(g.currentTime() == stamp)
    }

    @Test func sendRefusesAtTopOfRange() {
        var g = HLCGenerator(nodeID: 7, lastPhysical: Int64.max, lastLogical: Int32.max)
        let before = HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 7)
        #expect(throws: HLCError.counterExhausted) {
            _ = try g.send(now: Int64.max)
        }
        #expect(g.currentTime() == before)
        #expect(throws: HLCError.counterExhausted) {
            _ = try g.send(now: 0)
        }
        #expect(g.currentTime() == before)
    }

    @Test func receiveRefusesAtTopOfRange() throws {
        var local = HLCGenerator(nodeID: 7, lastPhysical: Int64.max, lastLogical: Int32.max)
        let top = HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 7)
        #expect(throws: HLCError.counterExhausted) {
            _ = try local.receive(remote: HLC(physicalTime: Int64.max, logicalCount: 0, nodeID: 8), now: 0)
        }
        #expect(local.currentTime() == top)
        #expect(throws: HLCError.counterExhausted) {
            _ = try local.receive(remote: HLC(physicalTime: 5, logicalCount: 0, nodeID: 8), now: 5)
        }
        #expect(local.currentTime() == top)

        var equal = HLCGenerator(nodeID: 7, lastPhysical: Int64.max, lastLogical: 0)
        #expect(throws: HLCError.counterExhausted) {
            _ = try equal.receive(remote: HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 8), now: 0)
        }
        #expect(equal.currentTime() == HLC(physicalTime: Int64.max, logicalCount: 0, nodeID: 7))

        var remote = HLCGenerator(nodeID: 7, lastPhysical: 100, lastLogical: 0)
        #expect(throws: HLCError.counterExhausted) {
            _ = try remote.receive(remote: HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 8), now: 100)
        }
        #expect(remote.currentTime() == HLC(physicalTime: 100, logicalCount: 0, nodeID: 7))
        #expect(try remote.send(now: 100) == HLC(physicalTime: 100, logicalCount: 1, nodeID: 7))
    }
}
