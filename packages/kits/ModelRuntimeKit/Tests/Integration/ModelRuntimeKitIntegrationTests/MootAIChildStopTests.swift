#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

/// A graceful stop that the child holds open: a memory sample does not wait
/// for it, and no next child starts before the old one exits. And the
/// graceful-stop budget seam.
@Suite("MootAIChild stop", .processQuiet(.shared))
struct MootAIChildStopTests: MootAIChildFixtures {

/// The idle exit's graceful stop holds the actor for as long as the child runs
/// on after its stdin closes. A memory sample must not wait on that stop: it
/// returns while the stop is still held, and reports the stopping child's own
/// bytes, since the child is alive and `p` is the first memory owner. The child
/// exits only once `release` exists, so a watchdog creates it 1.5 s after the
/// sample is issued, and a sample that blocks still ends.
@Test("a memory sample during a held graceful stop returns before the stop ends")
func aSampleDuringAHeldGracefulStopReturnsBeforeTheStopEnds() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aSampleDuringAHeldGracefulStopReturnsBeforeTheStopEnds") }
    let root = try scratch()
    let release = root.appendingPathComponent("release")
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    // Answers the load, reads stdin to EOF, and writes the `eof` marker.
    // It exits normally only once `release` exists.
    let mootai = try child(#"next; /bin/cat "$0/ack.bin"; while read -r line; do :; done; : > "$0/eof"; "#
        + #"while [ ! -e "$0/release" ]; do /bin/sleep 0.02; done"#, in: root,
                           limits: MootAIChildLimits(idleSeconds: 0.2))
    await mootai.modelChild(creating: "p").setGracefulExitSeconds(2)
    try await releasingHeldChild(mootai, release: release) {
        timing.mark("backend-call")
        let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        timing.mark("backend-return")
        timing.mark("eof-observation-call")
        try #require(await appears(root.appendingPathComponent("eof"), within: 3))
        timing.mark("eof-observed")
        let releases = ReleaseCount()
        await withTaskGroup(of: RuntimeMemorySample?.self) { tasks in
            defer { tasks.cancelAll() } // The group joins both sampling and watchdog before returning.
            tasks.addTask {
                timing.mark("memory-sample-call")
                let sample = await backend.observedMemory(now: Date())
                timing.mark("memory-sample-return")
                return sample
            }
            tasks.addTask {
                guard (try? await Task.sleep(for: .milliseconds(1_500))) != nil else { return nil }
                releases.record()
                FileManager.default.createFile(atPath: release.path, contents: nil)
                return nil
            }
            var sampled: RuntimeMemorySample?
            while sampled == nil, let result = await tasks.next() { sampled = result }
            #expect(releases.count == 0, "the sample waited for the held stop to end")
            #expect(sampled?.workerBytes != nil, "the stopping child is alive and is the first owner's process")
        }
        timing.mark("stop-release")
        FileManager.default.createFile(atPath: release.path, contents: nil)
        // The actor hop completes after stop and reap; health starts no child.
        #expect(await mootai.childLaunches() == 1)
        #expect(await mootai.health() == nil)
        timing.mark("post-stop-health-return")
    }
    timing.mark("release-and-unload-return")
}

/// A real backend request arrives while stop is held, before its actor hop can
/// run. The next child must not overlap the first. A watchdog releases the held
/// child after arrival so the request can complete even when it correctly waits;
/// that delay is a release backstop, not evidence that the request arrived.
@Test("a request during a held stop starts the next child only after the old one exits")
func aRequestDuringAHeldStopStartsItsChildOnlyAfterTheOldChildExits() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aRequestDuringAHeldStopStartsItsChildOnlyAfterTheOldChildExits") }
    let root = try scratch()
    let release = root.appendingPathComponent("release")
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    try frames([ack(2)], in: root, "ack2.bin")
    try frames([classified(3)], in: root, "answer3.bin")
    // The marker checks birth time AND this directory's unique token in the
    // command, and excludes the new child's own pid. An unrelated reused pid
    // therefore cannot masquerade as the first shell, even within the same second.
    let mootai = try child(#"/usr/bin/touch "$0/start.$$"; if [ -e "$0/one" ]; then first=$(/bin/cat "$0/one"); "#
        + #"if [ "$first" != "$$" ] && kill -0 "$first" 2>/dev/null && [ "$(/bin/ps -p "$first" -o lstart=)" = "$(/bin/cat "$0/birth.one")" ]; then "#
        + #"case "$(/bin/ps -p "$first" -o command=)" in *"$0"*) /usr/bin/touch "$0/overlap";; esac; fi; "#
        + #"next; /bin/cat "$0/ack2.bin"; next; /bin/cat "$0/answer3.bin"; exec /bin/cat > /dev/null; fi; echo $$ > "$0/one"; "#
        + #"/bin/ps -p $$ -o lstart= > "$0/birth.one"; next; /bin/cat "$0/ack.bin"; while read -r line; do :; done; : > "$0/eof"; "#
        + #"while [ ! -e "$0/release" ]; do /bin/sleep 0.02; done"#, in: root,
                           limits: MootAIChildLimits(idleSeconds: 0.2))
    let model = mootai.modelChild(creating: "p")
    await model.setGracefulExitSeconds(2)
    try await releasingHeldChild(mootai, release: release) {
        timing.mark("backend-call")
        let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        timing.mark("backend-return")
        timing.mark("eof-observation-call")
        try #require(await appears(root.appendingPathComponent("eof"), within: 3))
        timing.mark("eof-observed")
        let firstPID = try #require(Int32(try String(contentsOf: root.appendingPathComponent("one"), encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)))
        let firstIdentity = try #require(processIdentity(firstPID))
        let arrivals = model.classificationRequestsArrived()
        try await withThrowingTaskGroup(of: RuntimeClassification?.self) { tasks in
            // Release before the group's implicit join, including on a thrown
            // requirement; cancelAll cancels BOTH classification and watchdog.
            defer {
                FileManager.default.createFile(atPath: release.path, contents: nil)
                tasks.cancelAll()
            }
            tasks.addTask {
                timing.mark("classification-call")
                let answer = try await backend.classify(request())
                timing.mark("classification-return")
                return answer
            }
            try #require(await classificationArrives(at: model, after: arrivals, within: 1))
            timing.mark("classification-arrival-observed")
            let held = try startFiles(in: root)
            #expect(held.count == 1, "\(held)")
            tasks.addTask {
                guard (try? await Task.sleep(for: .milliseconds(300))) != nil else { return nil }
                timing.mark("watchdog-stop-release")
                FileManager.default.createFile(atPath: release.path, contents: nil)
                return nil
            }
            var answered: RuntimeClassification?
            while answered == nil, let result = try await tasks.next() { answered = result }
            let answer = try #require(answered)
            #expect(answer.scores == [RuntimeScore(labelID: "a", value: 0.25)])
            let starts = try startFiles(in: root)
            #expect(starts.count == 2, "\(starts)")
            #expect(await mootai.childLaunches() == 2)
            #expect(!FileManager.default.fileExists(atPath: root.appendingPathComponent("overlap").path),
                    "overlap: the next child started before the old child exited")
            #expect(MootAIMemoryProbe.residentBytes(of: firstIdentity) == nil,
                    "overlap: the old birth identity still runs when the next child answers")
        }
        #expect(await gone(firstIdentity, within: 1))
        timing.mark("old-identity-gone-checked")
    }
    timing.mark("release-and-unload-return")
}

/// Invalid budgets fall back to the default, even after a valid override, and
/// must never reach Duration's potentially trapping floating-point conversion.
@Test("invalid graceful-stop budgets reset to the default", arguments: [Double.nan, .infinity, -.infinity, -1, 3601, .greatestFiniteMagnitude])
func invalidGracefulStopBudgetsUseTheDefault(_ seconds: Double) async throws {
    let model = try MootAIChild(executableURL: URL(fileURLWithPath: "/bin/sh")).modelChild(creating: "p")
    await model.setGracefulExitSeconds(0.3)
    #expect(await model.setGracefulExitSeconds(seconds) == MootAIProcess.gracefulExitSeconds)
}

/// Finite budgets inside the documented interval are applied exactly, endpoints included.
@Test("valid graceful-stop budgets are retained", arguments: [0.0, 0.3, 3600.0])
func validGracefulStopBudgetsAreRetained(_ seconds: Double) async throws {
    let model = try MootAIChild(executableURL: URL(fileURLWithPath: "/bin/sh")).modelChild(creating: "p")
    #expect(await model.setGracefulExitSeconds(seconds) == seconds)
}
}
#endif
