// CoreAICallGateTests fixtures shared by the split files of the suite declared in CoreAICallGateTests.swift.

import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension CoreAICallGateTests {
    final class NeverTimer: @unchecked Sendable {
        private let lock = NSLock()
        private var cancelled = false
        private var waiter: CheckedContinuation<Void, Never>?

        func wait() async throws {
            await withTaskCancellationHandler {
                await withCheckedContinuation { continuation in
                    let resume = lock.withLock {
                        if cancelled { return true }
                        waiter = continuation
                        return false
                    }
                    if resume { continuation.resume() }
                }
            } onCancel: {
                let continuation = lock.withLock {
                    cancelled = true
                    let saved = waiter
                    waiter = nil
                    return saved
                }
                continuation?.resume()
            }
            try Task.checkCancellation()
        }
    }

    static func bounds(_ recorder: DurationRecorder = DurationRecorder(),
                        sleep: @escaping @Sendable (Duration) async throws -> Void) -> CoreAICallBounds {
        CoreAICallBounds(run: .seconds(30), sleep: { duration in
            recorder.add(duration)
            try await sleep(duration)
        })
    }

    struct RuntimeFault: Error, CustomStringConvertible, Equatable {
        let marker: Int
        var description: String { "transient KernelError \(marker)" }
    }

    struct LookupFault: Error, Equatable {
        let marker: Int
    }

    enum UntimedResult: Equatable {
        case value(Int), fault(LookupFault), cancelled, dead(String), other(String)
    }

    struct UntimedRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let deadFirst: Bool
        let call: @Sendable (CoreAICallGate, @escaping @Sendable () throws -> Int) async throws -> Int
        let op: @Sendable () throws -> Int
        let expected: UntimedResult
        let opCalls: Int
    }

    static let lookupCall: @Sendable (CoreAICallGate, @escaping @Sendable () throws -> Int) async throws -> Int = {
        gate, op in try await gate.lookup(op)
    }
    static let offPoolCall: @Sendable (CoreAICallGate, @escaping @Sendable () throws -> Int) async throws -> Int = {
        _, op in try await CoreAICallGate.offPool(op)
    }
    static let untimedRows = [
        UntimedRow(testDescription: "lookup returns its value", deadFirst: false, call: lookupCall,
                   op: { 7 }, expected: .value(7), opCalls: 1),
        UntimedRow(testDescription: "lookup rethrows its op's error", deadFirst: false, call: lookupCall,
                   op: { throw LookupFault(marker: 91) }, expected: .fault(LookupFault(marker: 91)), opCalls: 1),
        UntimedRow(testDescription: "lookup rethrows Core AI's own CancellationError", deadFirst: false, call: lookupCall,
                   op: { throw CancellationError() }, expected: .cancelled, opCalls: 1),
        UntimedRow(testDescription: "offPool returns its value", deadFirst: false, call: offPoolCall,
                   op: { 8 }, expected: .value(8), opCalls: 1),
        UntimedRow(testDescription: "offPool rethrows its op's error", deadFirst: false, call: offPoolCall,
                   op: { throw LookupFault(marker: 92) }, expected: .fault(LookupFault(marker: 92)), opCalls: 1),
        UntimedRow(testDescription: "lookup on a dead gate throws modelDead without its op", deadFirst: true,
                   call: lookupCall, op: { 7 }, expected: .dead("model-u: dead since prediction threw an error"),
                   opCalls: 0),
    ]

    static func untimedResult(_ call: () async throws -> Int) async -> UntimedResult {
        do { return .value(try await call()) }
        catch let fault as LookupFault { return .fault(fault) }
        catch is CancellationError { return .cancelled }
        catch EncoderError.modelDead(let text) { return .dead(text) }
        catch { return .other("\(error)") }
    }

    final class InlineTimerExecutor: TaskExecutor, @unchecked Sendable {
        private let lock = NSLock()
        private var jobs = 0

        func enqueue(_ job: consuming ExecutorJob) {
            lock.withLock { jobs += 1 }
            UnownedJob(job).runSynchronously(on: asUnownedTaskExecutor())
        }

        var jobCount: Int { lock.withLock { jobs } }
    }

    final class SyncStall: @unchecked Sendable {
        let started = DispatchSemaphore(value: 0)
        let release = DispatchSemaphore(value: 0)
        let finished = DispatchSemaphore(value: 0)

        func wait() {
            started.signal()
            release.wait()
            finished.signal()
        }

        func waitFor(_ semaphore: DispatchSemaphore) async {
            await withCheckedContinuation { continuation in
                DispatchQueue.global().async {
                    semaphore.wait()
                    continuation.resume()
                }
            }
        }
    }

    actor LookupCaller {
        let gate: CoreAICallGate
        init(gate: CoreAICallGate) { self.gate = gate }

        func lookup(_ stall: SyncStall) async throws -> Int {
            try await gate.lookup {
                stall.wait()
                return 1
            }
        }

        func otherCall() -> Int { 42 }
    }
}
