#if os(macOS)
import Darwin
import Foundation
import Testing
@testable import ModelRuntimeKit

/// A graceful stop's grace: a child that ignores the end of its stdin lives
/// through it, then is killed.
@Suite("MootAIChild grace", .processQuiet(.shared))
struct MootAIChildGraceTests: MootAIChildFixtures {

/// A child that ignores stdin's EOF stays alive for the configured grace (1 s),
/// then dies and is reaped. Time from the explicit unload to the process-exit
/// notification, not to an actor hop: a blocked actor could otherwise hide an
/// early kill. The EOF marker separately proves the child received stdin's end
/// while still alive. The child marks it with shell builtins (`read` to the end
/// of stdin, then a `:` redirection), avoiding process launches within the 1 s
/// grace on a loaded host. The marker wait ends when the marker appears, the
/// child ends (including as a zombie), or 10 s elapses. A `stdin-eof` timing
/// mark records an observation of the kernel's EOF flag on the child's stdin;
/// its absence does not prove EOF was not delivered. Marker or not, the test
/// records the exit notification and how the child ended (`ended signal=9` for
/// the grace's SIGKILL) before the marker requirement can fail. The
/// exit-notification stream is finished by a 3 s timeout scheduled before the unload.
@Test("a child that ignores the end of its stdin is killed after the grace; health then reports no child")
func aChildThatIgnoresItsStdinEndIsKilledAfterTheGrace() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aChildThatIgnoresItsStdinEndIsKilledAfterTheGrace") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    let release = root.appendingPathComponent("release")
    // After EOF the child waits for release instead of exiting. Cleanup creates
    // release even if an assertion throws, then unloads the child.
    let mootai = try child(#"echo $$ > "$0/pid"; next; /bin/cat "$0/ack.bin"; while read -r line; do :; done; : > "$0/eof"; "#
        + #"while [ ! -e "$0/release" ]; do /bin/sleep 0.02; done"#, in: root, limits: MootAIChildLimits(idleSeconds: 30))
    let graceSeconds: TimeInterval = 1
    let model = mootai.modelChild(creating: "p")
    await model.setGracefulExitSeconds(graceSeconds)
    try await releasingHeldChild(mootai, release: release) {
        timing.mark("backend-call")
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
        timing.mark("backend-return")
        let pidText = try String(contentsOf: root.appendingPathComponent("pid"), encoding: .utf8)
        let pid = try #require(Int32(pidText.trimmingCharacters(in: .whitespacesAndNewlines)))
        let identity = try #require(processIdentity(pid))
        let (exits, continuation) = AsyncStream<ContinuousClock.Instant>.makeStream()
        let exit = DispatchSource.makeProcessSource(identifier: pid, eventMask: .exit, queue: .global())
        exit.setEventHandler {
            continuation.yield(.now)
            continuation.finish()
        }
        exit.resume()
        let ending = ChildEnding(pid: pid)
        let timeout = DispatchWorkItem { continuation.finish() }
        DispatchQueue.global().asyncAfter(deadline: .now() + 3, execute: timeout)
        defer {
            timeout.cancel()
            exit.cancel()
            continuation.finish()
        }
        try await withThrowingTaskGroup(of: Void.self) { stops in
            // Release before joining the stop even when a requirement throws.
            defer {
                FileManager.default.createFile(atPath: release.path, contents: nil)
                stops.cancelAll()
            }
            var load = 0.0
            if getloadavg(&load, 1) == 1 { timing.mark(String(format: "load=%.1f", load)) }
            // The idle timer cannot stop this child first. Record before the
            // explicit unload closes stdin and starts MootAIProcess.end's grace.
            let stopBegan = ContinuousClock.now
            timing.mark("unload-call")
            // Diagnostic only: when the end of stdin reaches the child, read by
            // this process from the kernel, so it does not wait on the child to run.
            stops.addTask {
                while MootAIMemoryProbe.residentBytes(of: identity) != nil && !Task.isCancelled {
                    if let record = pipeRecord(pid, 0), record.pipeinfo.pipe_status & pipeEOF != 0 {
                        timing.mark("stdin-eof")
                        return
                    }
                    try? await Task.sleep(for: .milliseconds(5))
                }
            }
            stops.addTask { await model.unload(packageID: "p") }
            // Poll for at most 10 s, the Rust twin's `eventually` bound; stop
            // polling when the marker appears or the child can no longer write it.
            let eof = root.appendingPathComponent("eof")
            let deadline = ContinuousClock.now.advanced(by: .seconds(10))
            while !FileManager.default.fileExists(atPath: eof.path), MootAIMemoryProbe.residentBytes(of: identity) != nil,
                  ContinuousClock.now < deadline {
                try? await Task.sleep(for: .milliseconds(10))
            }
            let marked = FileManager.default.fileExists(atPath: eof.path)
            timing.mark(marked ? "eof-observed"
                        : MootAIMemoryProbe.residentBytes(of: identity) == nil ? "exit-before-eof" : "eof-wait-expired")
            var notifications = exits.makeAsyncIterator()
            if !marked {
                // A miss still records when and how the child ended before the requirement fails:
                // the instant the exit notification fired, then when this test read it.
                if let diedAt = await notifications.next() {
                    timing.mark("exit-notification", at: diedAt)
                    timing.mark("exit-notification-read")
                }
                timing.mark("ended \(ending?.reason() ?? "unknown")")
            }
            try #require(marked, "the child did not mark the end of its stdin before it ended")
            #expect(MootAIMemoryProbe.residentBytes(of: identity) != nil,
                    "the child was killed before the EOF marker was observed")
            let diedAt = try #require(await notifications.next(), "the child did not exit within 3 seconds")
            timing.mark("exit-notification", at: diedAt)
            timing.mark("exit-notification-read")
            timing.mark("ended \(ending?.reason() ?? "unknown")")
            let elapsed = stopBegan.duration(to: diedAt)
            // Allow 100 ms of timing tolerance, not a shorter grace budget.
            #expect(elapsed >= .seconds(graceSeconds) - .milliseconds(100),
                    "the child died before the configured graceful-stop grace elapsed")
            #expect(elapsed < .seconds(5))
            try await stops.waitForAll()
            timing.mark("unload-return")
            #expect(await mootai.health() == nil)
            #expect(await gone(identity, within: 1))
            timing.mark("gone-checked")
        }
    }
}
}
#endif
