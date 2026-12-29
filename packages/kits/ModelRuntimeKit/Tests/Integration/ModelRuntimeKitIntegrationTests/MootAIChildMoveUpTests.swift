#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAIChild move up", .processQuiet(.shared))
struct MootAIChildMoveUpTests: MootAIChildFixtures {
    @Test("move up waits for in-flight answers and preserves GPU-first", arguments: [false, true])
    func moveUpAfterAnswers(_ gpuFirst: Bool) async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let offset: UInt64 = gpuFirst ? 1 : 0
        if gpuFirst {
            var refusal = MootAIProtocol.Response.failure(requestID: 1, error: "refused", errorCode: "waiting")
            refusal.loadState = [ModelLoadStatus(model: "p", state: .waiting,
                reason: "refused; restart mootai with --gpu-first \"p\"")]
            try frames([refusal], in: root, "refusal.bin")
        }
        try frames([ack(1 + offset)], in: root, "ack.bin")
        var signal = classified(3 + offset, 0.75)
        signal.loadState = [ModelLoadStatus(model: "p", state: .runningLower, unit: .gpu,
            reason: "compiled entry in place on neural-engine; moving up between requests")]
        try frames([signal], in: root, "signal.bin")
        try frames([classified(2 + offset, 0.5)], in: root, "held.bin")
        try frames([ack(4)], in: root, "restart-ack.bin")
        try frames([classified(5)], in: root, "same.bin")
        let refusal = gpuFirst ? #"if [ ! -e "$0/refused" ]; then /usr/bin/touch "$0/refused"; next; /bin/cat "$0/refusal.bin"; exec /bin/cat > /dev/null; fi; "# : ""
        let script = #"echo "$@" >> "$0/arguments"; "# + refusal
            + #"if [ -e "$0/active" ]; then next; /bin/cat "$0/restart-ack.bin"; next; /bin/cat "$0/same.bin"; exec /bin/cat > /dev/null; fi; "#
            + #"/usr/bin/touch "$0/active"; next; /bin/cat "$0/ack.bin"; next; /usr/bin/touch "$0/held"; "#
            + #"next; /bin/cat "$0/signal.bin"; while [ ! -e "$0/go" ]; do /bin/sleep 0.02; done; "#
            + #"/bin/cat "$0/held.bin"; next; /bin/cat "$0/same.bin"; exec /bin/cat > /dev/null"#
        let mootai = try child(script, in: root)
        let go = root.appendingPathComponent("go")
        try await releasingHeldChild(mootai, release: go) {
            defer { FileManager.default.createFile(atPath: go.path, contents: nil) }
            let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
            let held = Task { try await backend.classify(request()) }
            defer { held.cancel() }
            try #require(await appears(root.appendingPathComponent("held"), within: 10))
            #expect(try await backend.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.75)])
            #expect(await mootai.childLaunches() == (gpuFirst ? 2 : 1))
            FileManager.default.createFile(atPath: go.path, contents: nil)
            #expect(try await held.value.scores == [RuntimeScore(labelID: "a", value: 0.5)])
            #expect(try await backend.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
            #expect(await mootai.childLaunches() == 2)
            let arguments = try String(contentsOf: root.appendingPathComponent("arguments"), encoding: .utf8)
            #expect(arguments == (gpuFirst ? "\n--gpu-first p\n" : "\n\n"))
        }
    }
}
#endif
