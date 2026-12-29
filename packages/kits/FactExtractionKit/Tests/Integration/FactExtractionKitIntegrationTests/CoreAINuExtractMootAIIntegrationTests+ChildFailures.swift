import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#endif
@testable import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

#if os(macOS)
/// A mootai child that answers after the flat request timeout but inside the
/// request's deadline is waited for: the shaped exchange's watchdog follows
/// the deadline. Without a deadline the flat timeout still applies.
@Test("over mootai a shaped exchange waits for its deadline, not the flat timeout")
func mootaiShapedExchangeWaitsForItsDeadline() async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    // The child answers request 1 two seconds after reading it, past the one-second flat timeout.
    let frame = try answerFile([.rawSuccess(requestID: 1, output: #"{"age": []}"#)], in: root, "answer.bin")
    func client() throws -> CoreAINuExtractFactExtractor {
        try tinyClient(over: try scriptedMootAI(#"next; /bin/sleep 2; /bin/cat "$0"; exec /bin/cat > /dev/null"#, file: frame),
                       root: root, requestTimeoutSeconds: 1)
    }
    // Build clients serially because both write tokenizer.json; their separate children can wait side by side.
    let deadlineClient = try client()
    let flatTimeoutClient = try client()
    let deadline = Int64((Date().timeIntervalSince1970 + 20) * 1000)
    let budget = FactWorkBudget(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 4, deadlineUnixMilliseconds: deadline)
    async let deadlineAnswer = deadlineClient.generatePrompt("prompt", budget: budget)
    async let flatTimeoutCheck: Void = {
        await #expect(throws: FactExtractionError.self) {
            _ = try await flatTimeoutClient.generatePrompt("prompt", budget: FactWorkBudget(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 4))
        }
    }()
    let answer = try await deadlineAnswer
    #expect(answer == #"{"age": []}"#)
    await flatTimeoutCheck
}

/// A mootai child whose breaker is open is `unavailable` to the Tiny
/// extractor, so its work stays queued: three children that exit at once.
@Test("an open mootai breaker is unavailable to the Tiny extractor")
func anOpenBreakerIsUnavailableToTheTiny() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("anOpenBreakerIsUnavailableToTheTiny") }
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let client = try tinyClient(over: try scriptedMootAI("exit 1", file: root), root: root)
    let budget = FactWorkBudget(maximumInputTokens: 64, maximumChunks: 1, maximumFacts: 1)
    timing.mark("generation-1-call")
    await #expect(throws: FactExtractionError.self) { _ = try await client.generatePrompt("p", budget: budget) }
    timing.mark("generation-1-return")
    timing.mark("generation-2-call")
    do {
        _ = try await client.generatePrompt("p", budget: budget)
        Issue.record("a third dead child answered")
    } catch FactExtractionError.unavailable(let message) {
        #expect(message.hasPrefix("mootai: "), "\(message)")
    }
    timing.mark("generation-2-return")
}

/// Rust twin: `tiny_extraction_client::tests::a_child_failure_is_the_extractors_error`.
@Test("a child runtime failure is the Tiny extractor's error", arguments: [
    (RuntimeFailure.cancelled, FactExtractionError.inferenceFailed("mootai request cancelled")),
    (RuntimeFailure.unavailableBackend, FactExtractionError.unavailable("mootai: unavailableBackend")),
])
func aChildRuntimeFailureIsTheExtractorsError(failure: RuntimeFailure, expected: FactExtractionError) async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let frame = try answerFile([.classifierFailure(requestID: 1, failure)], in: root, "answer.bin")
    let child = try scriptedMootAI(#"next; /bin/cat "$0"; exec /bin/cat > /dev/null"#, file: frame)
    let client = try tinyClient(over: child, root: root)
    let budget = FactWorkBudget(maximumInputTokens: 64, maximumChunks: 1, maximumFacts: 1)
    await #expect(throws: expected) {
        _ = try await client.generatePrompt("p", budget: budget)
    }
}

/// A start that the mootai child refuses because its previous child was killed and
/// is not yet reaped (S-196, `MootAIFailure.previousChildNotExited`) is
/// `unavailable` to the Tiny extractor, naming the child, so its work stays queued.
/// The first request outlives its watchdog, which kills the child; the reap is held
/// past the 0.3 s reap deadline, so the second request's start is refused.
@Test("a start refused by an unreaped previous mootai child is unavailable to the Tiny extractor")
func aStartRefusedByAnUnreapedChildIsUnavailableToTheTiny() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aStartRefusedByAnUnreapedChildIsUnavailableToTheTiny") }
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let pidFile = root.appendingPathComponent("child.pid")
    // S-360: pid first narrows the slow-shell-start race, as in the Rust twin;
    // it is not a guarantee. Exec preserves the recorded pid through the wedge.
    let child = try scriptedMootAI(#"printf '%s' "$$" > "$0"; next; exec /bin/sleep 30"#, file: pidFile)
    let hold = HeldKill()
    defer { hold.release() }
    let modelChild = child.modelChild(creating: TinyExtractionOperation.model)
    await modelChild.setGracefulExitSeconds(0.3)
    await modelChild.setReapObservation { hold.observe($0) }
    // S-360: the Rust twin's request watchdog budget.
    let client = try tinyClient(over: child, root: root, requestTimeoutSeconds: 3)
    let budget = FactWorkBudget(maximumInputTokens: 64, maximumChunks: 1, maximumFacts: 1)
    timing.mark("watchdog-generation-call")
    await #expect(throws: FactExtractionError.timedOut("mootai request deadline exceeded")) {
        _ = try await client.generatePrompt("p", budget: budget)
    }
    timing.mark("watchdog-generation-return")
    let pid = try #require(Int32(try String(contentsOf: pidFile, encoding: .utf8)))
    timing.mark("pid-read")
    #expect(await modelChild.unreapedProcessID() == pid, "the killed child is not pending while its reap is held")
    timing.mark("refused-generation-call")
    await #expect(throws: FactExtractionError.unavailable("mootai: the previous child \(pid) has not exited 0.3 s after its kill")) {
        _ = try await client.generatePrompt("p", budget: budget)
    }
    timing.mark("refused-generation-return")
    #expect(await child.childLaunches() == 1, "the refused start launched a child")
    hold.release()
    timing.mark("reap-released")
    timing.mark("shutdown-call")
    await client.shutdown()
    timing.mark("shutdown-return")
}
#endif
