import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders

private final class StalledExecutor: TaskExecutor, @unchecked Sendable {
    private let lock = NSLock()
    private var jobs: [UnownedJob] = []
    private var waiter: CheckedContinuation<Bool, Never>?
    private var cancelled = false

    func enqueue(_ job: consuming ExecutorJob) {
        let job = UnownedJob(job)
        let continuation = lock.withLock { () -> CheckedContinuation<Bool, Never>? in
            jobs.append(job)
            guard jobs.count == 2 else { return nil }
            defer { waiter = nil }
            return waiter
        }
        continuation?.resume(returning: true)
    }

    func waitForSecondJob() async -> Bool {
        await withTaskCancellationHandler {
            await withCheckedContinuation { continuation in
                let result: Bool? = lock.withLock {
                    if jobs.count >= 2 { return true }
                    if cancelled { return false }
                    waiter = continuation
                    return nil
                }
                if let result { continuation.resume(returning: result) }
            }
        } onCancel: {
            let continuation = lock.withLock {
                cancelled = true
                defer { waiter = nil }
                return waiter
            }
            continuation?.resume(returning: false)
        }
    }

    var jobCount: Int { lock.withLock { jobs.count } }
}

private final class TimerObservations: @unchecked Sendable {
    private let lock = NSLock()
    private var durations: [Duration] = []
    private var calls = 0

    func record(_ duration: Duration) { lock.withLock { durations.append(duration) } }
    func call() { lock.withLock { calls += 1 } }
    var recordedDurations: [Duration] { lock.withLock { durations } }
    var callCount: Int { lock.withLock { calls } }
}

private func checkTimer(
    step: String,
    expectedDuration: Duration,
    expectedError: EncoderError,
    expectedDeadReason: String? = nil,
    invoke: @escaping @Sendable (CoreAICallGate, TimerObservations) async throws -> Int
) async {
    let executor = StalledExecutor()
    let timerExecutor = CoreAICallGateTests.InlineTimerExecutor()
    let observations = TimerObservations()
    let bounds = CoreAICallBounds(run: .seconds(30)) {
        observations.record($0)
    }
    let gate = CoreAICallGate(modelID: "model-timer", bounds: bounds)
    let caller = Task { () -> Result<Int, any Error> in
        do {
            return .success(try await CoreAICallGate.$executor.withValue(executor) {
                try await CoreAICallGate.$timerExecutor.withValue(timerExecutor) {
                    try await invoke(gate, observations)
                }
            })
        } catch {
            return .failure(error)
        }
    }
    let watchdog = Task {
        if await executor.waitForSecondJob() { caller.cancel() }
    }
    let result = await caller.value
    watchdog.cancel()
    await watchdog.value
    // The one job is the op's (the timer is not on this executor), and it never ran.
    #expect(executor.jobCount == 1, "the gate executor for \(step) holds \(executor.jobCount) jobs, expected the op's only")

    guard case .failure(let error) = result else {
        Issue.record("expected deadlineExceeded for \(step), got a value")
        return
    }
    #expect((error as? EncoderError) == expectedError, "expected deadlineExceeded for \(step), got \(error)")
    guard (error as? EncoderError) == expectedError else { return }
    #expect(observations.recordedDurations == [expectedDuration])
    #expect(timerExecutor.jobCount >= 1, "the timer for \(step) did not run on the bound timer executor")
    #expect(gate.deadReason == expectedDeadReason)
    if let expectedDeadReason {
        await #expect(throws: EncoderError.modelDead(expectedDeadReason)) {
            _ = try await gate.run("next") { observations.call(); return 1 }
        }
    }
    #expect(observations.callCount == 0)
}

@Suite("Core AI call gate timer off executor")
private struct CoreAICallGateTimerTests {
    @Test("the timer executor defaults to CoreAITimerExecutor")
    func timerExecutorDefaultsToCoreAITimerExecutor() {
        #expect(CoreAICallGate.timerExecutor === CoreAITimerExecutor.shared)
    }

    @Test("prediction deadline survives a stalled gate executor")
    func predictionTimerDoesNotUseGateExecutor() async {
        await checkTimer(
            step: "prediction",
            expectedDuration: .seconds(30),
            expectedError: .deadlineExceeded("model-timer: prediction did not return within 30.0 seconds"),
            expectedDeadReason: "model-timer: dead since prediction did not return within 30.0 seconds"
        ) { gate, observations in
            try await gate.run("prediction") { observations.call(); return 1 }
        }
    }
}
