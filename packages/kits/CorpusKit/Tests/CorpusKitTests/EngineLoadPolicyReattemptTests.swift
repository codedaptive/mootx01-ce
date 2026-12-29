import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport
import ModelRuntimeKit

private final class AttemptLog: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [ComputePlacement.Unit] = []
    var attempts: [ComputePlacement.Unit] { lock.withLock { recorded } }
    func record(_ unit: ComputePlacement.Unit) { lock.withLock { recorded.append(unit) } }
}

private final class FakeLoad: @unchecked Sendable {
    private let lock = NSLock()
    private var deadReason: String?
    private var recorded: [ComputePlacement.Unit] = []

    var dead: String? { lock.withLock { deadReason } }
    var attempts: [ComputePlacement.Unit] { lock.withLock { recorded } }

    func markDead() { lock.withLock { deadReason = "model died" } }

    func load<T>(_ unit: ComputePlacement.Unit, _ op: () throws -> T) throws -> T {
        try lock.withLock {
            recorded.append(unit)
            if let deadReason { throw EncoderError.modelDead(deadReason) }
        }
        return try op()
    }
}

private struct TransientFault: Error, CustomStringConvertible {
    var description: String { "transient engine failure" }
}
private struct EngineRefusal: Error, CustomStringConvertible {
    var description: String { "engine refused" }
}

private func policy(sleep: @escaping @Sendable (Duration) async throws -> Void = { _ in },
                    refusalRule: ModelProcessPolicy.EngineRefusalRule = .fallBack,
                    noteRefusal: @escaping @Sendable () -> Void = {}) -> EngineLoadPolicy {
    EngineLoadPolicy(tries: 3, backoff: [.milliseconds(500), .milliseconds(1500)],
                     reattemptInterval: .seconds(60), sleep: sleep,
                     now: { fatalError("the re-attempt walk reads no clock") },
                     refusalRule: refusalRule, noteRefusal: noteRefusal)
}

@Suite("Engine load policy reattempt")
struct EngineLoadPolicyReattemptTests {
    @Test("a model marked dead before a re-attempt starts no load")
    func deadBeforeReattempt() async {
        let fake = FakeLoad()
        let placement = ComputePlacement.fallback(.cpu, reason: "busy")
        fake.markDead()
        let outcome = await policy().reattempt(from: placement, deadReason: { fake.dead }) { unit in
            try fake.load(unit) { 1 }
        }
        #expect(fake.attempts == [])
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.cpu, reason: "busy"))
    }

    @Test("dead between the engine attempt and the transient retry")
    func deadBeforeTransientRetry() async {
        let fake = FakeLoad()
        let outcome = await policy(sleep: { _ in fake.markDead() })
            .reattempt(from: .fallback(.cpu, reason: "busy"), deadReason: { fake.dead }) { unit -> Int in
                try fake.load(unit) { throw TransientFault() }
            }
        #expect(fake.attempts == [.neuralEngine])
        #expect(fake.dead == "model died")
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.cpu, reason: "busy"))
    }

    @Test("a successful engine load after death leaves CPU placement unchanged")
    func deathDuringSuccessfulEngineLoad() async {
        let fake = FakeLoad()
        let outcome = await policy().reattempt(from: .fallback(.cpu, reason: "busy"), deadReason: { fake.dead }) { unit in
            try fake.load(unit) {
                fake.markDead()
                return 1
            }
        }
        #expect(fake.attempts == [.neuralEngine])
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.cpu, reason: "busy"))
    }

    @Test("a refused engine load after death leaves GPU placement and reason unchanged")
    func deathDuringRefusedEngineLoad() async {
        let fake = FakeLoad()
        let outcome = await policy().reattempt(from: .fallback(.gpu, reason: "busy"), deadReason: { fake.dead }) { unit -> Int in
            try fake.load(unit) {
                fake.markDead()
                throw EngineRefusal()
            }
        }
        #expect(fake.attempts == [.neuralEngine])
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.gpu, reason: "busy"))
    }

    @Test("under the wait rule a refused engine load after death notes the refusal once and tries no GPU")
    func deathDuringRefusedEngineLoadUnderWait() async {
        let fake = FakeLoad()
        let notes = CallCount()
        let outcome = await policy(refusalRule: .wait, noteRefusal: { notes.add() })
            .reattempt(from: .fallback(.cpu, reason: "busy"), deadReason: { fake.dead }) { unit -> Int in
                try fake.load(unit) {
                    fake.markDead()
                    throw EncoderError.engineRefused("engine refused")
                }
            }
        #expect(notes.value == 1)
        #expect(fake.attempts == [.neuralEngine])
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.cpu, reason: "busy"))
    }

    @Test("a pure modelDead from the engine attempt on a CPU fallback tries no GPU")
    func deadEngineStopsWalk() async {
        let log = AttemptLog()
        let outcome = await policy().reattempt(from: .fallback(.cpu, reason: "busy"), deadReason: { nil }) { unit -> Int in
            log.record(unit)
            throw EncoderError.modelDead("transient engine refusal")
        }
        #expect(log.attempts == [.neuralEngine])
        guard case .stayed(let actual) = outcome else { Issue.record("expected unchanged placement"); return }
        #expect(actual == .fallback(.cpu, reason: "busy"))
    }

    @Test("a live re-attempt moves to the engine")
    func liveEngineMoves() async {
        let fake = FakeLoad()
        let outcome = await policy().reattempt(from: .fallback(.cpu, reason: "busy"), deadReason: { fake.dead }) { unit in
            try fake.load(unit) { 17 }
        }
        #expect(fake.attempts == [.neuralEngine])
        guard case .moved(let value, let placement) = outcome else { Issue.record("expected a move"); return }
        #expect(value == 17)
        #expect(placement == .neuralEngine)
    }

}
