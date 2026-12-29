#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

/// A child that dies: the resend to a fresh child, the crash report, and the
/// endings that are not crashes.
@Suite("MootAIChild deaths", .processQuiet(.shared))
struct MootAIChildDeathTests: MootAIChildFixtures {

/// The child aborts (as Core AI does on an engine refusal) while it holds a
/// classification: the parent lives, the package is reported for its compiled
/// cache, and the request is resent to a fresh child, which loads the package
/// again first. Child 1 answers the load (1) and aborts on the classification
/// (2); child 2 answers the reload (3) and the classification (4).
@Test("a child that aborts on a request is replaced and the request resent; the package is reported once")
func anAbortedRequestIsResentToAFreshChild() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "first.bin")
    try frames([ack(3)], in: root, "second-load.bin")
    try frames([classified(4)], in: root, "second-answer.bin")
    let deaths = DeathLog()
    // The answering process measures as the child: it is exec'd before it answers, so the
    // memory read right after the answer never meets the shell mid-exec.
    let mootai = try child(#"if [ -e "$0/started" ]; then next; /bin/cat "$0/second-load.bin"; next; exec /bin/cat "$0/second-answer.bin" -; fi; "#
        + #"/usr/bin/touch "$0/started"; next; /bin/cat "$0/first.bin"; next; kill -ABRT $$"#, in: root,
        onChildDeath: { deaths.add($0) })
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    let request = request()
    #expect(try await backend.classify(request) == RuntimeClassification(requestID: request.requestID,
        scores: [RuntimeScore(labelID: "a", value: 0.25)], coveredLabels: 1, truncated: false))
    #expect(await mootai.childLaunches() == 2)
    #expect(deaths.all == ["p"])
    // One process is reported once: the first package loaded reports the child.
    #expect(await backend.observedMemory(now: Date()).workerBytes != nil)
    await backend.unload()
    #expect(await backend.observedMemory(now: Date()).workerBytes == nil)
}

/// A child that closed its stdin makes the next frame's write fail. The pipe is
/// marked F_SETNOSIGPIPE, so that is EPIPE and a typed error, not a SIGPIPE
/// that would end this test process.
@Test("a frame written to a child that closed its stdin is a typed error, never SIGPIPE")
func writeToAChildWithNoReaderIsTyped() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; exec 0<&-; /usr/bin/touch "$0/closed"; exec /bin/sleep 5"#, in: root)
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    try #require(await appears(root.appendingPathComponent("closed"), within: 5))
    // MootAIChild's hasEnded(within: 1) matches Rust's ENDED_WITHIN: after a pipe
    // closes, this window checks for the child's own exit before attributing the failure.
    await #expect(throws: MootAIFailure.self) { _ = try await backend.classify(request()) }
}

@Test("a load the child holds is never timed and ends on the child's answer")
func aHeldLoadEndsOnTheChildsAnswer() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1, "q")], in: root, "ack.bin")
    let deaths = DeathLog()
    let mootai = try child(#"next; /usr/bin/touch "$0/loading"; while [ ! -e "$0/answer" ]; do /bin/sleep 0.02; done; /bin/cat "$0/ack.bin"; exec /bin/cat > /dev/null"#,
                           in: root, onChildDeath: { deaths.add($0) })
    let answer = root.appendingPathComponent("answer")
    let package = try descriptor("q")
    let load = Task { try await mootai.backend(descriptor: package, judgeTemplateSHA256: nil) }
    defer {
        FileManager.default.createFile(atPath: answer.path, contents: nil)
        load.cancel()
    }
    try #require(await appears(root.appendingPathComponent("loading"), within: 5))
    let model = try #require(mootai.modelChild("q"))
    #expect(await model.watchdogTimeouts() == [nil])
    #expect(await model.requestsInFlight() == 1)
    try Data().write(to: answer)
    let backend = try await load.value
    #expect(backend.packageID == "q")
    #expect(await mootai.childLaunches() == 1)
    #expect(deaths.all.isEmpty)
}

/// A child that exits, or is ended by a signal someone sends (SIGTERM, SIGINT
/// from a Ctrl-C), or answers a frame that does not decode, has not crashed on
/// the engine: no package is reported. After an exit or a signal the resend's
/// reload is answered with the first child's frame (request 1), out of
/// protocol, so the request fails; the frame that does not decode is a
/// protocol fault and is not resent.
// The undecodable-frame fixture leaves a 1 s margin for the parent to read the
// protocol fault before the later abort could be classified as a crash; the
// margin protects that ordering but does not guarantee it under scheduling delays (S-343).
@Test("an exit, a sent signal or a protocol fault reports no package")
func endingsThatAreNotCrashesReportNothing() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("endingsThatAreNotCrashesReportNothing") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try (Data([0, 0, 0, 3]) + Data("{x}".utf8)).write(to: root.appendingPathComponent("garbage.bin"))
    // The garbage ending's sleep holds none of the shell's descriptors, so the sleep orphaned
    // when the protocol fault kills the shell keeps none of the test's output pipes open.
    for ending in ["kill -TERM $$", "kill -INT $$", "exit 1", #"/bin/cat "$0/garbage.bin"; /bin/sleep 1 </dev/null >/dev/null 2>&1; kill -ABRT $$"#] {
        let quiet = DeathLog()
        let mootai = try child(#"next; /bin/cat "$0/ack.bin"; next; "# + ending, in: root, onChildDeath: { quiet.add($0) })
        timing.mark("\(ending) backend-call")
        let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        timing.mark("\(ending) backend-return")
        timing.mark("\(ending) classification-call")
        await #expect(throws: MootAIFailure.self, "\(ending)") { _ = try await backend.classify(request()) }
        timing.mark("\(ending) classification-return")
        #expect(quiet.all.isEmpty, "\(ending)")
    }
}
}
#endif
