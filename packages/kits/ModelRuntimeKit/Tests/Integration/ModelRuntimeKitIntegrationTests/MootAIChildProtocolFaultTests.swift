#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

private typealias W = MootAIProtocol

/// Answers out of protocol: each ends the child, fails its request with
/// `malformedResponse` and is never resent. Each script answers every request
/// it reads, so a resend would show as a second child.
@Suite("MootAIChild protocol faults", .processQuiet(.shared))
struct MootAIChildProtocolFaultTests: MootAIChildFixtures {

/// A mootai of another build refuses this parent's protocol version with a
/// frame of its own version. That is a protocol fault, not a death: the
/// request fails with `malformedResponse` and is not resent, since a fresh
/// child of the same executable would refuse it the same way.
@Test("a protocol-version refusal from the child is a protocol fault and is not resent")
func aProtocolVersionRefusalIsNotResent() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let refusal = W.Response(protocolVersion: W.version - 1, requestID: 1, result: nil, rawOutput: nil,
                             error: "unsupported mootai protocol \(W.version)")
    try frames([refusal], in: root, "refusal.bin")
    let deaths = DeathLog()
    let mootai = try child(#"while next; do /bin/cat "$0/refusal.bin"; done"#, in: root, onChildDeath: { deaths.add($0) })
    do {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        Issue.record("a refused protocol version loaded the package")
    } catch MootAIFailure.malformedResponse(let message) {
        #expect(message.contains("protocol \(W.version - 1)"), "\(message)")
    }
    #expect(await mootai.childLaunches() == 1)
    #expect(deaths.all.isEmpty)
}

/// A child that answers every request it reads with a frame that does not decode
/// (a length of 3, then `{x}`) has broken the protocol: the request fails with
/// `malformedResponse` and is not resent, since a fresh child of the same
/// executable would answer the same way.
@Test("a frame that does not decode is a protocol fault and is not resent")
func aFrameThatDoesNotDecodeIsNotResent() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aFrameThatDoesNotDecodeIsNotResent") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try (Data([0, 0, 0, 3]) + Data("{x}".utf8)).write(to: root.appendingPathComponent("garbage.bin"))
    let deaths = DeathLog()
    let mootai = try child(#"while next; do /bin/cat "$0/garbage.bin"; done"#, in: root, onChildDeath: { deaths.add($0) })
    timing.mark("backend-call")
    do {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        Issue.record("an undecodable frame loaded the package")
    } catch MootAIFailure.malformedResponse(_) {
    } catch {
        Issue.record("an undecodable frame failed with \(error), not malformedResponse")
    }
    timing.mark("backend-return")
    #expect(await mootai.childLaunches() == 1)
    #expect(deaths.all.isEmpty)
}

/// A child that answers every request it reads with a well-formed frame of this
/// protocol for request 999, which nothing holds in flight, has broken the
/// protocol in the same way: the request fails with `malformedResponse` and is
/// not resent.
@Test("an answer to no request in flight is a protocol fault and is not resent")
func anAnswerToNoRequestInFlightIsNotResent() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(999)], in: root, "stray.bin")
    let deaths = DeathLog()
    let mootai = try child(#"while next; do /bin/cat "$0/stray.bin"; done"#, in: root, onChildDeath: { deaths.add($0) })
    do {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        Issue.record("an answer to no request in flight loaded the package")
    } catch MootAIFailure.malformedResponse(_) {
    } catch {
        Issue.record("an answer to no request in flight failed with \(error), not malformedResponse")
    }
    #expect(await mootai.childLaunches() == 1)
    #expect(deaths.all.isEmpty)
}
}
#endif
