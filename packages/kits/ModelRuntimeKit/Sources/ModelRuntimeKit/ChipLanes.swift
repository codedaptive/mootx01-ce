import Foundation
import Synchronization

/// One lane per chip, each with one running and one waiting slot, run in
/// arrival order by one task, so different chips work at once and a chip never
/// idles between two requests. Work past the two slots is refused, never
/// queued: the caller paces itself on `free()` (pull pacing).
public final class ChipLanes: Sendable {
    public static let slotsPerChip = 2
    private let lanes: [ModelComputeUnit: Lane]

    /// Three lanes, one task each.
    public init() {
        lanes = Dictionary(uniqueKeysWithValues: ModelComputeUnit.allCases.map { ($0, Lane()) })
    }

    /// Run `work` on `unit`'s lane when a slot is free, free the slot, then
    /// hand the result to `deliver` (so what it reports already counts the
    /// slot free). False, and nothing runs, when both slots are held.
    public func submit<T: Sendable>(on unit: ModelComputeUnit, _ work: @escaping @Sendable () async -> T,
                                    then deliver: @escaping @Sendable (T) async -> Void) -> Bool {
        guard let lane = lanes[unit], lane.admit() else { return false }
        lane.run {
            let value = await work()
            lane.release()
            await deliver(value)
        }
        return true
    }

    /// Free slots per chip at the call.
    public func free() -> ChipSlotCount {
        ChipSlotCount(neuralEngine: lanes[.neuralEngine]?.free ?? 0, gpu: lanes[.gpu]?.free ?? 0,
                      cpu: lanes[.cpu]?.free ?? 0)
    }

    /// Run everything submitted, then stop the lanes.
    public func finish() async {
        for lane in lanes.values { await lane.finish() }
    }

    private final class Lane: Sendable {
        private let held = Mutex(0)
        private let jobs: AsyncStream<@Sendable () async -> Void>.Continuation
        private let runner: Task<Void, Never>

        init() {
            let (stream, jobs) = AsyncStream.makeStream(of: (@Sendable () async -> Void).self)
            self.jobs = jobs
            runner = Task { for await job in stream { await job() } }
        }

        func admit() -> Bool {
            held.withLock { count in
                guard count < ChipLanes.slotsPerChip else { return false }
                count += 1
                return true
            }
        }

        func run(_ job: @escaping @Sendable () async -> Void) { jobs.yield(job) }
        func release() { held.withLock { $0 -= 1 } }
        var free: Int { held.withLock { ChipLanes.slotsPerChip - $0 } }

        func finish() async {
            jobs.finish()
            await runner.value
        }
    }
}
