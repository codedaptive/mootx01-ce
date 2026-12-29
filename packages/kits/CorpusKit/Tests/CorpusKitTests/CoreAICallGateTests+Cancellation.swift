// CoreAICallGateTests: cancellation tests. The suite and its traits are declared in CoreAICallGateTests.swift.

import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension CoreAICallGateTests {
    @Test("a prediction's own cancellation is rethrown and kills the model")
    func runOperationCancellationKillsModel() async {
        let calls = CallCount()
        let gate = CoreAICallGate(modelID: "run-cancel", bounds: Self.bounds { _ in try await NeverTimer().wait() })
        #expect(!Task.isCancelled)
        await #expect(throws: CancellationError.self) {
            _ = try await gate.run("prediction") { () async throws -> Int in throw CancellationError() }
        }
        #expect(gate.deadReason != nil)
        do {
            _ = try await gate.run("next") { calls.add(); return 1 }
            Issue.record("expected a dead model")
        } catch EncoderError.modelDead {
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(calls.value == 0)
    }

    @Test("a completed prediction returns its value and keeps the model live")
    func runSuccess() async throws {
        let gate = CoreAICallGate(modelID: "model-g", bounds: Self.bounds { _ in try await NeverTimer().wait() })
        #expect(try await gate.run("prediction") { 73 } == 73)
        #expect(gate.deadReason == nil)
    }

    @Test("cancellation during or before a prediction leaves the model live")
    func cancellationLeavesModelLive() async {
        let stall = AsyncStall()
        let gate = CoreAICallGate(modelID: "model-h", bounds: Self.bounds { _ in try await NeverTimer().wait() })
        let running = Task { try await gate.run("prediction") { await stall.wait(); return 1 } }
        await stall.started.wait()
        running.cancel()
        await #expect(throws: CancellationError.self) { _ = try await running.value }
        #expect(gate.deadReason == nil)
        await stall.end()

        let ready = Latch()
        let proceed = Latch()
        let cancelled = Task {
            await ready.open()
            await proceed.wait()
            return try await gate.run("already cancelled") { 2 }
        }
        await ready.wait()
        cancelled.cancel()
        await proceed.open()
        await #expect(throws: CancellationError.self) { _ = try await cancelled.value }
        #expect(gate.deadReason == nil)
    }
}
