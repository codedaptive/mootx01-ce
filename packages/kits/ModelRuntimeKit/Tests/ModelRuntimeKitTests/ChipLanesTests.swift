import Foundation
import Testing
@testable import ModelRuntimeKit

extension ModelHostTests {
    @Test("a chip takes one running and one waiting request; a third is refused; free counts the released slot")
    func lanesHoldTwoPerChip() async throws {
        let lanes = ChipLanes()
        let gate = AsyncStream.makeStream(of: Void.self)
        let delivered = AsyncStream.makeStream(of: ChipSlotCount.self)
        let blocked: @Sendable () async -> Int = { for await _ in gate.stream { break }; return 1 }
        let first = lanes.submit(on: .neuralEngine, blocked, then: { _ in delivered.continuation.yield(lanes.free()) })
        let second = lanes.submit(on: .neuralEngine, { 2 }, then: { _ in delivered.continuation.yield(lanes.free()) })
        let third = lanes.submit(on: .neuralEngine, { 3 }, then: { _ in })
        #expect(first && second && !third)
        #expect(lanes.free() == ChipSlotCount(neuralEngine: 0, gpu: 2, cpu: 2))
        let otherChip = lanes.submit(on: .gpu, { 4 }, then: { _ in })
        #expect(otherChip)
        gate.continuation.yield()
        var reports: [ChipSlotCount] = []
        for await report in delivered.stream {
            reports.append(report)
            if reports.count == 2 { break }
        }
        // Each delivery runs after its own slot is freed, in arrival order.
        #expect(reports.map(\.neuralEngine) == [1, 2])
        await lanes.finish()
    }
}
