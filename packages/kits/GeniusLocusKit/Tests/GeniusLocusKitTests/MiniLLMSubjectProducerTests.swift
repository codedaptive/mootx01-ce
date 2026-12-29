// MiniLLMSubjectProducerTests.swift
//
// Verification for the Apple subject rider's deterministic parts: the
// post-pass, the re-ask, the respond deadline, the tier list and error
// classification. The live
// on-device model tests are in the validation group
// (GeniusLocusKitValidationTests' MiniLLMSubjectProducerValidationTests).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

private final class DeadlineTestState: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [Duration] = []

    func record(_ duration: Duration) {
        lock.withLock { recorded.append(duration) }
    }

    var durations: [Duration] { lock.withLock { recorded } }
}

#if canImport(FoundationModels)
import FoundationModels

@Suite("MiniLLM subject rider — Apple producer")
struct MiniLLMSubjectProducerTests {
    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func deadlineMakesNeverAnsweringModelUnavailable() async throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let state = DeadlineTestState()
        let producer = MiniLLMSubjectProducer(
            deadline: .seconds(7),
            makeSession: { NeverAnsweringSubjectSession() },
            schedule: { duration, fire in
                state.record(duration)
                fire()
            })
        do {
            _ = try await producer.subject(forContent: "A subject.")
            Issue.record("Expected an unavailable error")
        } catch SubjectProducerError.unavailable {
        } catch {
            Issue.record("Expected an unavailable error, got \(error)")
        }
        #expect(state.durations == [.seconds(7)])
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func unrecognisedErrorIsRefusedWithItsText() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "X", code: 7)
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func gateHErrorChainIsRefusedWithItsText() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "FoundationModels.LanguageModelError", code: -1,
            userInfo: [NSMultipleUnderlyingErrorsKey: [NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 15)]])
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func cancellationIsUnavailable() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error = CancellationError()
        #expect(MiniLLMSubjectProducer.classify(error) == .unavailable(reason: "\(error)"))
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func subjectProducerErrorsPassThrough() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let refused: any Error = SubjectProducerError.refused(reason: "content")
        let unavailable: any Error = SubjectProducerError.unavailable(reason: "service")
        #expect(MiniLLMSubjectProducer.classify(refused) == .refused(reason: "content"))
        #expect(MiniLLMSubjectProducer.classify(unavailable) == .unavailable(reason: "service"))
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"), arguments: [
        ("FoundationModels.LanguageModelError", 1, true),
        ("FoundationModels.LanguageModelError", 8, true),
        ("FoundationModels.SystemLanguageModel.Error", 0, true),
        ("FoundationModels.LanguageModelSession.Error", 0, true),
        ("FoundationModels.LanguageModelSession.GenerationError", 6, true),
        ("FoundationModels.LanguageModelSession.GenerationError", 1, true),
        ("FoundationModels.LanguageModelSession.GenerationError", 7, true),
        ("FoundationModels.LanguageModelError", -999, false),
        ("test.unrelated", 1, false),
    ])
    func bridgedServiceMomentsAreUnavailable(domain: String, code: Int, unavailable: Bool) throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error = NSError(domain: domain, code: code)
        let expected: SubjectProducerError = unavailable
            ? .unavailable(reason: "\(error)") : .refused(reason: "\(error)")
        #expect(MiniLLMSubjectProducer.classify(error) == expected)
    }

    @Test func modelRateLimitIsUnavailable() throws {
        guard #available(macOS 27.0, iOS 27.0, *) else {
            try Test.cancel("requires macOS 27 or iOS 27")
        }
        let error: any Error = LanguageModelError.rateLimited(.init(resetDate: nil, debugDescription: "rate limited"))
        #expect(MiniLLMSubjectProducer.classify(error) == .unavailable(reason: "\(error)"))
    }

    @Test func modelGuardrailViolationIsRefused() throws {
        guard #available(macOS 27.0, iOS 27.0, *) else {
            try Test.cancel("requires macOS 27 or iOS 27")
        }
        let error: any Error = LanguageModelError.guardrailViolation(.init(debugDescription: "guardrail"))
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires macOS 26 or iOS 26 FoundationModels APIs"))
    func postProcessCollapsesAndUnwraps() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26 FoundationModels APIs")
        }
        #expect(MiniLLMSubjectProducer.postProcess("  Deploy gate changed.  ")
                == "Deploy gate changed.")
        #expect(MiniLLMSubjectProducer.postProcess("Line one\nline two")
                == "Line one line two")
        #expect(MiniLLMSubjectProducer.postProcess("\"Quoted subject line.\"")
                == "Quoted subject line.")
        #expect(MiniLLMSubjectProducer.postProcess("\r\n  \"Wrapped.\"  \r")
                == "Wrapped.")
    }

    /// An over-length answer is re-asked once, with the limit and its own
    /// length stated; the re-ask answer is returned even when it still
    /// overruns (the sweep cuts it), and an empty re-ask answer falls back to
    /// the first, as does a re-ask that throws (cancellation aside), so length
    /// never refuses a drawer.
    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires macOS 26 or iOS 26 FoundationModels APIs"))
    func overLengthAnswerIsReaskedOnceNeverRefused() async throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26 FoundationModels APIs")
        }
        let long = String(repeating: "x", count: 150), short = "A fitting subject."
        var asked: [Int] = []
        #expect(try await MiniLLMSubjectProducer.compressed(long) { asked.append($0); return short } == short)
        #expect(asked == [150])
        let stillLong = String(repeating: "y", count: 130)
        asked = []
        #expect(try await MiniLLMSubjectProducer.compressed(long) { asked.append($0); return stillLong } == stillLong)
        #expect(asked == [150])
        #expect(try await MiniLLMSubjectProducer.compressed(long) { _ in "" } == long)
        // A re-ask the model refuses keeps the first answer for the sweep to cut.
        #expect(try await MiniLLMSubjectProducer.compressed(long) { _ in
            throw SubjectProducerError.refused(reason: "guardrail") } == long)
        // A re-ask that misses its deadline keeps the first answer too.
        #expect(try await MiniLLMSubjectProducer.compressed(long) { _ in
            throw SubjectProducerError.unavailable(reason: "no answer within 60 seconds") } == long)
        await #expect(throws: CancellationError.self) {
            _ = try await MiniLLMSubjectProducer.compressed(long) { _ in throw CancellationError() }
        }
        #expect(try await MiniLLMSubjectProducer.compressed(short) { _ in Issue.record("re-asked"); return "" } == short)
        #expect(MiniLLMSubjectProducer.compressionPrompt(length: 150)
                == "That is 150 characters, over the limit. Restate it in at most 120 characters: "
                    + "one sentence, the same claim, fewer identifiers.")
    }

    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires macOS 26 or iOS 26 FoundationModels APIs"))
    func producerDeclaresTheModelTierAndLadder() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26 FoundationModels APIs")
        }
        let p = MiniLLMSubjectProducer()
        #expect(p.pipelineVersion == DrawerStore.subjectPipelineMiniLLMV1)
        // The ladder by construction: deterministic tiers only — never
        // ai-v1, never its own tier.
        #expect(p.regeneratesPipelines == ["consolidation-v1", "seed-v1"])
        #expect(!p.regeneratesPipelines.contains("ai-v1"))
        #expect(!p.regeneratesPipelines.contains(p.pipelineVersion))
    }
}
#endif
