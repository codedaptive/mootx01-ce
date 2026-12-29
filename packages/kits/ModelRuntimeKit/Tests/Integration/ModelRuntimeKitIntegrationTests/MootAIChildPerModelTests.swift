#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAIChild per model", .processQuiet(.shared))
struct MootAIChildPerModelTests: MootAIChildFixtures {
    @Test("a model's load or run death moves only its child down", arguments: ["classifierLoad", "classify"])
    func perModelDeath(_ firstDeath: String) async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        for id in 1...40 {
            try frames([ack(UInt64(id), "p")], in: root, "p-\(id)")
            try frames([ack(UInt64(id), "q")], in: root, "q-\(id)")
            try frames([classified(UInt64(id))], in: root, "answer-\(id)")
        }
        let script = #"""
        echo "$$ $*" >> "$0/launches"
        while :; do
          set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1)
          [ $# -eq 4 ] || exit 0
          body=$(/bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null)
          id=${body#*\"requestId\":}; id=${id%%[!0-9]*}
          case "$body" in *'"q"'*) model=q ;; *) model=p ;; esac
          echo "$$" >> "$0/$model-pids"
          case "$body" in *'"classifierLoad"'*) kind=classifierLoad ;; *) kind=classify ;; esac
          if [ "$model" = p ] && [ -e "$0/die-$kind" ]; then
            /bin/rm "$0/die-$kind"; exit 1
          fi
          if [ "$kind" = classifierLoad ]; then /bin/cat "$0/$model-$id"; else /bin/cat "$0/answer-$id"; fi
        done
        """#
        let mootai = try child(script, in: root)
        let q = try await mootai.backend(descriptor: try descriptor("q"), judgeTemplateSHA256: nil)
        try Data().write(to: root.appendingPathComponent("die-\(firstDeath)"))
        let p = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        #expect(try await p.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
        let launchesAfterFirst = try String(contentsOf: root.appendingPathComponent("launches"), encoding: .utf8)
        #expect(launchesAfterFirst.contains("--start-unit gpu"))
        try Data().write(to: root.appendingPathComponent("die-classify"))
        #expect(try await p.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
        let launchesAfterSecond = try String(contentsOf: root.appendingPathComponent("launches"), encoding: .utf8)
        #expect(launchesAfterSecond.contains("--start-unit cpu"))
        try Data().write(to: root.appendingPathComponent("die-classify"))
        do {
            _ = try await p.classify(request())
            Issue.record("a death on cpu must fail")
        } catch let MootAIFailure.inferenceFailed(reason) {
            #expect(reason.hasPrefix("mootai child died on its last unit (cpu):"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(try await q.classify(request()).scores == [RuntimeScore(labelID: "a", value: 0.25)])
        let qPids = try String(contentsOf: root.appendingPathComponent("q-pids"), encoding: .utf8).split(separator: "\n")
        #expect(Set(qPids).count == 1)
        let qPid = try #require(qPids.first)
        let qLaunches = launchesAfterSecond.split(separator: "\n").filter { $0.split(separator: " ").first == qPid }
        #expect(qLaunches.count == 1)
        #expect(qLaunches.allSatisfy { !$0.contains("--start-unit") })
        await q.unload()
        await p.unload()
    }
}
#endif
