#if os(macOS)
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

/// A child left pending past its reap deadline: memory reads do not wait for
/// it, the backend maps its refusal, and a start launches once it is reaped.
@Suite("MootAIChild pending reap", .processQuiet(.shared))
struct MootAIChildPendingReapTests: MootAIChildFixtures {

/// G4 (S-196): while a reap is held, the previous child stays pending and a memory
/// read returns at once. An idle exit is the stop, so the package and its owner
/// stay registered and the memory read asks about the stopped child.
@Test("a held reap keeps the previous child pending, and a memory read does not wait for it")
func aHeldReapKeepsTheChildPendingAndMemoryReadsPromptly() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aHeldReapKeepsTheChildPendingAndMemoryReadsPromptly") }
    try await withHeldReap(limits: MootAIChildLimits(idleSeconds: 0.2), timing: timing) { held in
        timing.mark("pending-observation-call")
        let pending = await unreapedWithin(held.model, seconds: 2)
        timing.mark("pending-observation-return")
        #expect(pending == held.pid, "the previous child is not pending during its held reap: \(String(describing: pending))")
        timing.mark("memory-read-call")
        let read = ContinuousClock.now
        let bytes = held.child.residentBytes(owner: "p")
        #expect(read.duration(to: ContinuousClock.now) < .milliseconds(500), "the memory read waited on the held reap")
        timing.mark("memory-read-checked")
        #expect(bytes == nil, "the killed child reported resident bytes")
    }
}

/// G5 (S-196): once the held reap ends, the pending state clears and the next
/// start launches exactly one child. The refused start before it is G1's gate.
/// The order is fixed: the hold is released, the test waits for the pending state
/// to clear, and only then is the launch count read as the baseline for the
/// post-reap start.
@Test("once a held reap ends, the pending state clears and the next start launches exactly one child")
func aStartAfterAHeldReapEndsLaunchesExactlyOneChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aStartAfterAHeldReapEndsLaunchesExactlyOneChild") }
    try await withHeldReap(timing: timing) { held in
        let p = try descriptor("p")
        timing.mark("unload-call")
        await held.model.unload(packageID: "p")
        timing.mark("unload-return")
        var refusal: Error?
        timing.mark("refused-backend-call")
        do { _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil) } catch { refusal = error }
        timing.mark("refused-backend-return")
        #expect((refusal as? MootAIFailure) == MootAIFailure.previousChildNotExited(processID: held.pid, waitedSeconds: 0.3),
                "the start during the held reap was not refused with previousChildNotExited: \(String(describing: refusal))")
        timing.mark("reap-release")
        held.hold.release()
        // S-360: Rust's 5 s SETTLE ceiling; this returns as soon as pending clears.
        #expect(await pendingClears(held.model, within: 5), "the pending state did not clear after the reap ended")
        timing.mark("pending-clear-checked")
        let launchesBefore = await held.child.childLaunches()
        timing.mark("post-reap-backend-call")
        _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil)
        timing.mark("post-reap-backend-return")
        #expect(await held.child.childLaunches() == launchesBefore + 1,
                "the start after the reap did not launch exactly one child")
    }
}

/// A start after a held reap ends does not wait on the background reap: with
/// that poll parked inside an observation (as a cooperative pool held by
/// blocking work leaves it unscheduled), the start sees the reaped child itself
/// and launches. The poll is parked first, then the hold is released once
/// Foundation reports the child ended; on the start's own look the observation
/// reads the real state. The poll is let go before the test returns.
@Test("a start after a held reap ends launches without waiting on the background reap")
func aStartAfterAHeldReapEndsDoesNotWaitOnTheBackgroundReap() async throws {
    try await withHeldReap { held in
        let p = try descriptor("p")
        await held.model.unload(packageID: "p")
        let parked = Mutex(false)
        let leave = DispatchSemaphore(value: 0)
        held.hold.onNextObservation {
            parked.withLock { $0 = true }
            _ = leave.wait(timeout: .now() + 10)
        }
        defer { leave.signal() }
        // The background reap polls every 20 ms; its next poll takes the rendezvous.
        let parkDeadline = ContinuousClock.now.advanced(by: .seconds(10))
        while !parked.withLock({ $0 }) && ContinuousClock.now < parkDeadline {
            try? await Task.sleep(for: .milliseconds(5))
        }
        try #require(parked.withLock { $0 }, "the background reap did not reach its observation")
        let endedDeadline = ContinuousClock.now.advanced(by: .seconds(10))
        while held.hold.lastProcess?.isRunning != false && ContinuousClock.now < endedDeadline {
            try? await Task.sleep(for: .milliseconds(5))
        }
        try #require(held.hold.lastProcess?.isRunning == false, "the killed child was not reaped")
        held.hold.release()
        let launchesBefore = await held.child.childLaunches()
        await #expect(throws: Never.self, "the start refused although the previous child had exited") {
            _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil)
        }
        #expect(await held.child.childLaunches() == launchesBefore + 1, "the start did not launch exactly one child")
        #expect(await held.model.unreapedProcessID() == nil)
    }
}

/// The Swift mapping (S-196 D1): a classification and a generation refused by a
/// held reap each reach their caller as `RuntimeFailure.unavailableBackend`, so the
/// work stays queued. The two backend entries map the refusal in separate catch
/// clauses (`MootAIBackend.classify` and `MootAIBackend.generate`), so each is
/// driven and asserted on its own, as the Rust twin
/// (`s196_mapping_runtime_entries_report_the_live_refusal_as_unavailable`) does.
@Test("a classification refused by a held reap reaches its caller as unavailableBackend")
func aClassificationRefusedByAHeldReapIsUnavailable() async throws {
    try await withHeldReap { held in
        await held.model.host(MootAIHosting(spanEncoder: URL(fileURLWithPath: "/fact-reap-deadline/span-encoder")))
        let text = String(describing: MootAIFailure.previousChildNotExited(processID: 42, waitedSeconds: 0.3))
        #expect(text == "mootai: the previous child 42 has not exited 0.3 s after its kill",
                "the refusal's text is not the Rust Display text: \(text)")
        var thrown: Error?
        do { _ = try await held.backend.classify(request()) } catch { thrown = error }
        #expect((thrown as? RuntimeFailure) == RuntimeFailure.unavailableBackend,
                "the classification refused by the held reap was not unavailableBackend: \(String(describing: thrown))")
        var generationThrown: Error?
        do {
            _ = try await held.backend.generate(StructuredGenerationRequest(requestID: UUID(),
                renderedInput: Data("text".utf8), maximumOutputTokens: 4, deadline: Date().addingTimeInterval(20)))
        } catch { generationThrown = error }
        #expect((generationThrown as? RuntimeFailure) == RuntimeFailure.unavailableBackend,
                "the generation refused by the held reap was not unavailableBackend: \(String(describing: generationThrown))")
    }
}

/// D3 (S-196): a child ended at once, not by a graceful stop, has its kill's reap
/// bounded and held in the same way. A request that outlives its watchdog kills the
/// child; with the reap held, the child is left pending (its pid reported, the
/// actor released after the 0.3 s reap deadline), a start is refused at once with
/// the typed error and launches nothing, and once the hold is released the pending
/// state clears and a start launches exactly one child.
@Test("a child killed by its watchdog with the reap held stays pending and refuses a start until it is reaped")
func aWatchdogKilledChildWithAHeldReapRefusesAStartUntilReaped() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aWatchdogKilledChildWithAHeldReapRefusesAStartUntilReaped") }
    try await withHeldReap(timing: timing, recordRelaunchPhases: true) { held in
        let p = try descriptor("p")
        let launchesBefore = await held.child.childLaunches()
        // The first child answers its load and then nothing, so this request is
        // ended by its 0.3 s watchdog, which kills the child (`childEnded`).
        timing.mark("watchdog-request-call")
        let began = ContinuousClock.now
        await #expect(throws: MootAIFailure.timedOut("mootai request deadline exceeded")) {
            _ = try await held.child.exchange(model: nil, timeoutSeconds: 0.3, answersWork: false) { id in
                .init(protocolVersion: MootAIProtocol.version, requestID: id, health: .init())
            }
        }
        // watchdog (0.3 s) + reap deadline (0.3 s) + 1 s margin: the actor was released at the deadline.
        #expect(began.duration(to: ContinuousClock.now) < .seconds(1.6), "the watchdog's kill held the actor past its reap deadline")
        timing.mark("watchdog-timeout-checked")
        #expect(await held.model.unreapedProcessID() == held.pid, "the killed child is not pending while its reap is held")
        var refusal: Error?
        timing.mark("refused-backend-call")
        do { _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil) } catch { refusal = error }
        timing.mark("refused-backend-return")
        #expect((refusal as? MootAIFailure) == MootAIFailure.previousChildNotExited(processID: held.pid, waitedSeconds: 0.3),
                "the start after the killed child was not refused with previousChildNotExited: \(String(describing: refusal))")
        #expect(await held.child.childLaunches() == launchesBefore, "the refused start launched a child")
        timing.mark("reap-release")
        held.hold.release()
        // S-360: Rust's 5 s SETTLE ceiling; this returns as soon as pending clears.
        #expect(await pendingClears(held.model, within: 5), "the pending state did not clear after the reap ended")
        timing.mark("pending-clear-checked")
        // The watchdog's request took id 2, so the next child's load carries id 3.
        try frames([ack(3)], in: held.root, "ack2.bin")
        timing.mark("post-reap-backend-call")
        _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil)
        timing.mark("post-reap-backend-return")
        let files = (try? FileManager.default.contentsOfDirectory(atPath: held.root.path)) ?? []
        for (marker, phase) in [("started.", "relaunch-shell-started"),
                                ("output.", "relaunch-first-output")] {
            for file in files where file.hasPrefix(marker) && file != "\(marker)\(held.pid)" {
                if let date = try? held.root.appendingPathComponent(file)
                    .resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate {
                    timing.record(phase, at: date)
                }
            }
        }
        #expect(await held.child.childLaunches() == launchesBefore + 1,
                "the start after the reap did not launch exactly one child")
    }
}
}
#endif
