#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

private typealias W = MootAIProtocol

/// Requests on the pipe: matched by id, paced by slot, resent after `noSlot`,
/// and left in the child when their caller is cancelled.
@Suite("MootAIChild exchange", .processQuiet(.shared))
struct MootAIChildExchangeTests: MootAIChildFixtures {

/// A cancellation never ends the shared child. A request cancelled before it
/// is written throws `CancellationError` and takes no request id; the next
/// classification is request 2, answered by the same child.
@Test("a request cancelled before it is written leaves the child")
func cancellationBeforeTheWriteLeavesTheChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("cancellationBeforeTheWriteLeavesTheChild") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([classified(2)], in: root, "answer.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/answer.bin"; exec /bin/cat > /dev/null"#, in: root)
    timing.mark("backend-call")
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    timing.mark("backend-return")
    timing.mark("cancelled-request-call")
    let cancelled = Task {
        withUnsafeCurrentTask { $0?.cancel() }
        return try await backend.classify(request())
    }
    await #expect(throws: CancellationError.self) { _ = try await cancelled.value }
    timing.mark("cancelled-request-return")
    timing.mark("cancel-call")
    await backend.cancel(requestID: UUID())
    timing.mark("cancel-return")
    timing.mark("classification-call")
    #expect(try await backend.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
    timing.mark("classification-return")
    #expect(await mootai.childLaunches() == 1)
    timing.mark("unload-call")
    await backend.unload()
    timing.mark("unload-return")
}

/// A request cancelled while the child runs it stops its caller waiting; the
/// child's answer (request 2, released after cancellation) is dropped, and the next request
/// (3) is answered by the same child.
@Test("a request cancelled while the child runs it leaves the child")
func cancellationInFlightLeavesTheChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("cancellationInFlightLeavesTheChild") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([classified(2, 0.5)], in: root, "two.bin")
    try frames([classified(3)], in: root, "three.bin")
    let go = root.appendingPathComponent("go")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /usr/bin/touch "$0/held"; "#
        + #"while [ ! -e "$0/go" ]; do /bin/sleep 0.02; done; /bin/cat "$0/two.bin"; "#
        + #"next; /bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#, in: root)
    // Keep go on disk until cleanup has stopped the child, even if a requirement throws.
    try await releasingHeldChild(mootai, release: go) {
        defer { FileManager.default.createFile(atPath: go.path, contents: nil) }
        timing.mark("backend-call")
        let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        timing.mark("backend-return")
        let inFlight = Task { try await backend.classify(request()) }
        defer { inFlight.cancel() }
        // Up to 10 s, the Rust twin's `eventually` bound (S-360): the wait returns the moment the
        // child marks the request held, so a passing run is no slower.
        try #require(await appears(root.appendingPathComponent("held"), within: 10))
        timing.mark("held-observed")
        inFlight.cancel()
        await #expect(throws: CancellationError.self) { _ = try await inFlight.value }
        timing.mark("cancellation-observed")
        FileManager.default.createFile(atPath: go.path, contents: nil)
        #expect(try await backend.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
        timing.mark("classification-3-return")
        #expect(await mootai.childLaunches() == 1)
    }
}

/// Requests run at once on one child, each answered by its request id: the
/// child reads two classifications (2 and 3) and answers the second first.
@Test("requests in flight together are each answered by their own request id")
func requestsAreMatchedByID() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([classified(3, 0.75), classified(2, 0.5)], in: root, "answers.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; next; /bin/cat "$0/answers.bin"; exec /bin/cat > /dev/null"#, in: root)
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    let first = Task { try await backend.classify(request()) }
    try await Task.sleep(for: .milliseconds(200))
    let second = Task { try await backend.classify(request()) }
    #expect(try await first.value.scores == [RuntimeScore(labelID: "a", value: 0.5)])
    #expect(try await second.value.scores == [RuntimeScore(labelID: "a", value: 0.75)])
    #expect(await mootai.childLaunches() == 1)
}

/// Pull pacing: the load's answer reports the package running on the GPU with
/// one free GPU slot. The first classification takes it; the second waits,
/// unsent, until the first's answer frees the slot, then goes as request 3.
@Test("a request waits for a free slot on its model's chip")
func aRequestWaitsForAFreeSlot() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    var loaded = ack(1)
    loaded.slots = ChipSlotCount(neuralEngine: 2, gpu: 1, cpu: 2)
    loaded.loadState = [ModelLoadStatus(model: "p", state: .running, unit: .gpu)]
    var answered = classified(2)
    answered.slots = ChipSlotCount(neuralEngine: 2, gpu: 1, cpu: 2)
    try frames([loaded], in: root, "ack.bin")
    try frames([answered], in: root, "two.bin")
    try frames([classified(3)], in: root, "three.bin")
    let go = root.appendingPathComponent("go")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /usr/bin/touch "$0/held"; "#
        + #"while [ ! -e "$0/go" ]; do /bin/sleep 0.02; done; /bin/cat "$0/two.bin"; "#
        + #"next; /bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#, in: root)
    try await releasingHeldChild(mootai, release: go) {
        defer { FileManager.default.createFile(atPath: go.path, contents: nil) }
        let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        let model = try #require(mootai.modelChild("p"))
        let first = Task { try await backend.classify(request()) }
        defer { first.cancel() }
        try #require(await appears(root.appendingPathComponent("held"), within: 10))
        let second = Task { try await backend.classify(request()) }
        defer { second.cancel() }
        let deadline = ContinuousClock.now.advanced(by: .seconds(10))
        while await model.requestsWaitingForSlot() != 1 {
            try #require(ContinuousClock.now < deadline, "the second request did not reach the slot wait")
            try await Task.sleep(for: .milliseconds(10))
        }
        #expect(await model.requestsInFlight() == 1)
        FileManager.default.createFile(atPath: go.path, contents: nil)
        _ = try await first.value
        _ = try await second.value
        #expect(await model.requestsInFlight() == 0)
    }
}

/// A `noSlot` answer (the child's lane was full) is resent: the child answers
/// the classification (2) with `noSlot`, then the resend (3) with its result.
@Test("a noSlot answer is resent")
func aNoSlotAnswerIsResent() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([W.Response.failure(requestID: 2, error: "no free slot on the gpu", errorCode: "noSlot")], in: root, "full.bin")
    try frames([classified(3)], in: root, "three.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/full.bin"; next; /bin/cat "$0/three.bin"; "#
        + #"exec /bin/cat > /dev/null"#, in: root)
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    #expect(try await backend.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
    #expect(await mootai.childLaunches() == 1)
}
}
#endif
