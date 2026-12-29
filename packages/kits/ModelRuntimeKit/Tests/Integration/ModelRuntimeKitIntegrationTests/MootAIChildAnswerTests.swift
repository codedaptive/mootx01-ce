#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

private typealias W = MootAIProtocol

/// One error answer and the failure its caller gets for it
/// (MODELRUNTIMEKIT_SPEC § The mootai child, Answers).
struct ErrorAnswerRow: Sendable, CustomTestStringConvertible {
    let error: String
    let code: String?
    let runtimeFailure: String?
    let expected: MootAIFailure
    var testDescription: String { "\(code ?? runtimeFailure ?? "no code")" }
}

/// What the child answers: a named runtime failure, its own error answers, a
/// generation, and the answers that are out of protocol.
@Suite("MootAIChild answers", .processQuiet(.shared))
struct MootAIChildAnswerTests: MootAIChildFixtures {

/// A named reserved marker reaches the caller as that `RuntimeFailure`,
/// so the finders map it as they do in process, and the child stays.
@Test("a runtime failure the child names reaches the caller as that case and keeps the child")
func namedRuntimeFailureKeepsTheChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("namedRuntimeFailureKeepsTheChild") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([W.Response.classifierFailure(requestID: 2, RuntimeFailure.reservedMarker)], in: root, "failure.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/failure.bin"; exec /bin/cat > /dev/null"#, in: root)
    timing.mark("backend-call")
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    timing.mark("backend-return")
    timing.mark("classification-call")
    await #expect(throws: RuntimeFailure.reservedMarker) { _ = try await backend.classify(request()) }
    timing.mark("classification-return")
    #expect(await mootai.childLaunches() == 1)
    timing.mark("unload-call")
    await backend.unload()
    timing.mark("unload-return")
}

/// Every other error answer reaches the caller as `answered`, with the child's
/// wire code (absent when it gave none) and text, for the caller's kit to map;
/// a runtime failure name no case has is `malformedResponse`.
@Test("an error answer reaches the caller with its wire code and text", arguments: [
    ErrorAnswerRow(error: "no such model", code: "modelOff", runtimeFailure: nil,
                   expected: .answered(code: "modelOff", message: "no such model")),
    ErrorAnswerRow(error: "boom", code: nil, runtimeFailure: nil, expected: .answered(code: nil, message: "boom")),
    ErrorAnswerRow(error: "out of memory", code: nil, runtimeFailure: "outOfMemory",
                   expected: .malformedResponse("mootai named an unknown runtime failure")),
])
func anErrorAnswerReachesTheCallerWithItsCode(_ row: ErrorAnswerRow) async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    var answer = W.Response.failure(requestID: 2, error: row.error, errorCode: row.code)
    answer.runtimeFailure = row.runtimeFailure
    try frames([ack(1)], in: root, "ack.bin")
    try frames([answer], in: root, "answer.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/answer.bin"; exec /bin/cat > /dev/null"#, in: root)
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    await #expect(throws: row.expected) { _ = try await backend.classify(request()) }
    #expect(await mootai.childLaunches() == 1)
    await backend.unload()
}

/// A waiting resource denial is an engine refusal without a child restart.
@Test("a waiting engine refusal reaches the caller as an engine refusal without restarting")
func aWaitingEngineRefusalReachesTheCaller() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    var answer = W.Response.failure(requestID: 2, error: "the Neural Engine refused p", errorCode: "waiting")
    answer.runtimeFailure = "resourceDenied"
    try frames([ack(1)], in: root, "ack.bin")
    try frames([answer], in: root, "answer.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/answer.bin"; exec /bin/cat > /dev/null"#, in: root)
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    await #expect(throws: ModelEngineRefusal(model: "p", reason: "the Neural Engine refused p")) {
        _ = try await backend.classify(request())
    }
    #expect(await mootai.childLaunches() == 1)
    await backend.unload()
}

/// LLMLingua's token scores run in the child as a `generate`: the child
/// answers the load (1) and the generation (2); a rendered input that is not
/// UTF-8 is refused before anything is written.
@Test("a generation crosses to the child and back as the backend's own output")
func generationCrossesTheChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("generationCrossesTheChild") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    var generation = W.Response(protocolVersion: W.version, requestID: 2, result: nil, rawOutput: nil, error: nil)
    generation.generation = .init(text: #"{"scores":[0.5]}"#, stopReason: "token-scores", inputTokens: 2, outputTokens: nil)
    try frames([ack(1)], in: root, "ack.bin")
    try frames([generation], in: root, "generation.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/generation.bin"; exec /bin/cat > /dev/null"#, in: root)
    timing.mark("backend-call")
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    timing.mark("backend-return")
    timing.mark("generation-call")
    let output = try await backend.generate(StructuredGenerationRequest(requestID: UUID(),
        renderedInput: Data(#"{"ids":[1]}"#.utf8), maximumOutputTokens: 4, deadline: Date().addingTimeInterval(20)))
    timing.mark("generation-return")
    #expect(output.bytes == Data(#"{"scores":[0.5]}"#.utf8) && output.stopReason == "token-scores")
    #expect(output.inputTokens == 2 && output.outputTokens == nil)
    timing.mark("invalid-generation-call")
    await #expect(throws: RuntimeFailure.inferenceFailed) {
        _ = try await backend.generate(StructuredGenerationRequest(requestID: UUID(), renderedInput: Data([0xff]),
                                                                   maximumOutputTokens: 4, deadline: Date().addingTimeInterval(20)))
    }
    timing.mark("invalid-generation-return")
    #expect(await mootai.childLaunches() == 1)
    timing.mark("unload-call")
    await backend.unload()
    timing.mark("unload-return")
}
}
#endif
