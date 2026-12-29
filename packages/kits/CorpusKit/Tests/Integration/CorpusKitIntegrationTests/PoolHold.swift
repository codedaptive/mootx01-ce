import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders

/// The parent suite of the tests that hold the whole pool; they run one at a time.
@Suite(.serialized) struct PoolHeldSuites {}

/// Holds `count` cooperative-pool threads blocked until released, with a probe task
/// submitted after the holders: the probe starts only if the pool has a thread left.
/// `fire` records whether the pool was fully held at that moment, then releases the holders.
final class PoolHold: @unchecked Sendable {
    private let lock = NSLock()
    private let semaphore = DispatchSemaphore(value: 0)
    private let allEntered = DispatchSemaphore(value: 0)
    private let probeSubmitted = DispatchSemaphore(value: 0)
    private let count: Int
    private var entered = 0
    private var released = false
    private var probeIsSubmitted = false
    private var probeStarted = false
    private var firedDuringHold = false

    init(count: Int) { self.count = count }

    func hold() {
        let last = lock.withLock {
            entered += 1
            return entered == count
        }
        if last { allEntered.signal() }
        semaphore.wait()
    }

    /// Submits the probe; call after every holder has been submitted.
    func submitProbe() {
        Task.detached { self.lock.withLock { self.probeStarted = true } }
        lock.withLock { probeIsSubmitted = true }
        probeSubmitted.signal()
    }

    /// Returns once every holder has entered and the probe is submitted, or after
    /// 30 seconds; `fire` checks which.
    func waitUntilHeld() {
        let deadline = DispatchTime.now() + 30
        _ = allEntered.wait(timeout: deadline)
        _ = probeSubmitted.wait(timeout: deadline)
    }

    func fire() {
        lock.withLock { firedDuringHold = entered == count && !released && probeIsSubmitted && !probeStarted }
        release()
    }

    func release() {
        let shouldRelease = lock.withLock {
            if released { return false }
            released = true
            return true
        }
        if shouldRelease {
            for _ in 0..<count { semaphore.signal() }
        }
    }

    var firedWhileHeld: Bool { lock.withLock { firedDuringHold } }

    /// Starts `count` holders on the pool, then the probe; a thread releases them after 30 seconds if nothing has.
    func startHolders() {
        Thread.detachNewThread {
            _ = DispatchSemaphore(value: 0).wait(timeout: .now() + 30)
            self.release()
        }
        for _ in 0..<count { Task.detached { self.hold() } }
        submitProbe()
    }
}

/// Calls the gate from an actor on its own serial queue, off the cooperative pool.
actor SerialGateCaller {
    private let queue = DispatchSerialQueue(label: "test.gate.caller")
    nonisolated var unownedExecutor: UnownedSerialExecutor { queue.asUnownedSerialExecutor() }

    func run(_ gate: CoreAICallGate, hold: PoolHold, started: AsyncStream<Void>.Continuation) async throws -> Int {
        let value = try await gate.run("prediction") {
            { started.yield(()); hold.waitUntilHeld() }()
            return 42
        }
        hold.fire()
        return value
    }

    func lookup(_ gate: CoreAICallGate, hold: PoolHold, started: AsyncStream<Void>.Continuation) async throws -> Int {
        let value = try await gate.lookup {
            started.yield(())
            hold.waitUntilHeld()
            return 42
        }
        hold.fire()
        return value
    }
}

/// Whether `gate.run` (or `gate.lookup`) returned to `SerialGateCaller` while every pool thread was held.
func gateResumesWhileHeld(lookup: Bool) async -> Bool {
    let hold = PoolHold(count: ProcessInfo.processInfo.activeProcessorCount)
    let (started, signal) = AsyncStream<Void>.makeStream()
    let bounds = CoreAICallBounds(run: .seconds(180), sleep: { try await CoreAICallBounds.dispatchSleep($0) })
    let gate = CoreAICallGate(modelID: "model-pool", bounds: bounds)
    let actor = SerialGateCaller()
    let caller = Task {
        if lookup { return try await actor.lookup(gate, hold: hold, started: signal) }
        return try await actor.run(gate, hold: hold, started: signal)
    }
    var iterator = started.makeAsyncIterator()
    _ = await iterator.next()
    hold.startHolders()
    let value = try? await caller.value
    return value == 42 && hold.firedWhileHeld && gate.deadReason == nil
}
