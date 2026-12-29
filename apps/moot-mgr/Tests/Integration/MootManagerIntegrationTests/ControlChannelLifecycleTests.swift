// Test file over 150 lines: one suite, kept whole in this file plus its +AcceptedRequests and +HeldConnection extensions (small-files rule 4 allows tests to 300).
// ControlChannelLifecycleTests.swift
//
// The control channel's accept-thread lifecycle: stop, repeated and concurrent stops,
// and restart. The admitted-request vectors continue in the +AcceptedRequests and
// +HeldConnection extensions.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Accept-thread lifecycle

/// An HTTP read API for a channel under test. Its manager is never started. The
/// lifecycle probes send an unknown verb, which answers without touching the store.
private func makeControlAPI() -> HTTPReadAPI {
    let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds")))
    return HTTPReadAPI(manager: manager, port: 0, controlToken: controlChannelTestToken,
                       startInstant: Date(timeIntervalSince1970: 1000))
}

@Suite("ControlChannel — accept-thread lifecycle")
struct ControlChannelLifecycleTests {

    // Contract under test: stop() attempts listener shutdown and waits for actual
    // thread exit. Nonblocking accept and a bounded idle wait make the loop independent
    // of the filesystem pathname. Each start() gets its own thread to join. stop() also
    // waits for every request the accept loop admitted: its verb completes, its reply is
    // written, and its descriptor closes before stop() returns.
    //
    // The thread is observed through its own `isFinished`, read right after stop()
    // returns. The check does not poll. A stop that returns while the accept loop is
    // still in accept() is therefore a failure, not a late success.
    //
    // The probe is a real request through the accept loop, so each check starts from a
    // channel that is accepting. The request is an unknown verb, so no store is touched.

    // The ordinary probes prove prior acceptance, not that the thread is currently
    // blocked in accept. Keep the renamed original socket reachable and prove that
    // it still reaches this channel before relying on it to rescue a failed stop.
    // Separate bounded waits, rather than the suite time limit, let the failing
    // implementation return a behavioral RED without hanging the test process.
    // Both waits are 10 s, together still inside the one-minute limit. The bound is a
    // margin, not a guarantee: it tells a slow stop from one stuck in accept, which never
    // finishes on its own, but no wall-clock bound covers every load (measured below).
    @Test("stop completes after its pathname disappears", .timeLimit(.minutes(1)))
    func stopCompletesAfterSocketPathDisappears() async throws {
        try await stopCompletesAfterSocketPathMutation("missing")
    }

    @Test("stop completes after its pathname is rebound to an unrelated listener",
          .timeLimit(.minutes(1)))
    func stopCompletesAfterSocketPathIsRebound() async throws {
        try await stopCompletesAfterSocketPathMutation("rebound")
    }

    /// The shared body of the two pathname vectors. `mutation` is "missing": the pathname
    /// is moved away, so nothing answers at it; or "rebound": an unrelated listener is bound
    /// to the pathname. Either way the original listener stays reachable at the retained path.
    private func stopCompletesAfterSocketPathMutation(_ mutation: String) async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let retainedPath = path + ".saved"
        let channel = ControlChannel(api: makeControlAPI(), socketPath: path)
        try await channel.start()
        let thread = await channel.capturedAcceptThreadForTest()
        var rescuePath = path
        var replacementFD: Int32 = -1
        defer {
            if replacementFD >= 0 { close(replacementFD) }
            unlink(path)
            unlink(retainedPath)
        }

        var setupError: (any Error)?
        do {
            _ = try #require(thread, "the real accept thread must be observable")
            let probe = await udsRoundTripToClose(socketPath: path, request: "/api/control/bogus\n")
            try #require(probe.contains("\"ok\":false"), "the channel must answer before pathname mutation")
            try FileManager.default.moveItem(atPath: path, toPath: retainedPath)
            rescuePath = retainedPath
            let retainedProbe = await udsRoundTripToClose(socketPath: retainedPath,
                                                          request: "/api/control/bogus\n")
            try #require(retainedProbe.contains("\"ok\":false"),
                         "the retained pathname must demonstrably reach the original listener")
            if mutation == "rebound" {
                replacementFD = socket(AF_UNIX, SOCK_STREAM, 0)
                try #require(replacementFD >= 0)
                var address = lifecycleSocketAddress(path)
                let bound = withUnsafePointer(to: &address) { pointer in
                    pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                        bind(replacementFD, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
                    }
                }
                try #require(bound == 0, "bind the unrelated replacement listener")
                try #require(listen(replacementFD, 1) == 0)
            }
            // Allow the listener an idle scheduling turn. This is not a claim of
            // kernel-state synchronization; completion and actual exit are asserted below.
            try await Task.sleep(for: .milliseconds(20))
        } catch {
            setupError = error
        }

        // A correct stop's accept loop exits within one 20 ms poll; a stop stuck in accept
        // never finishes on its own. The rest of stop is scheduling: the stop Task and its
        // actor resumes on the cooperative pool, and two hops onto the global
        // user-initiated queue (the thread-exit poll and the request-group notify).
        // Measured 2026-10-29, host at load average 75 to 100 on 18 cores: at most 29 ms;
        // 335 ms with the cooperative pool kept busy; 1.8 s to 102 s with that queue's
        // workers held by spinning work in the same process, the accept loop having
        // exited within 39 ms every time. So the wait only sends a broken stop to the
        // rescue below instead of hanging. Its 10 s is a margin for a loaded test
        // process, not a bound that a process with a saturated queue cannot exceed.
        let stop = BoundedControlStop(channel: channel, thread: thread)
        let completed = await stop.wait(seconds: 10)
        if setupError == nil {
            #expect(completed, "\(mutation): stop did not complete independently of the socket pathname")
            if completed {
                #expect(stop.threadFinishedAtReturn == true, "stop returned before actual thread exit")
                #expect(thread?.isFinished == true)
            }
        }
        if !completed {
            // Never close a captured live listener descriptor as a supposed rescue:
            // only a connection to the already-proven original listener is used.
            let connected = await connectLifecycleRescue(rescuePath)
            #expect(connected, "the proven original listener must remain reachable for rescue")
            // The rescue client closes at once (connectLifecycleRescue), so the woken
            // accept serves an end-of-file read and waits out no read deadline. Completion
            // then runs through the same scheduling as above, plus one user-initiated hop
            // for that read, and gets the same 10 s margin.
            let rescued = await stop.wait(seconds: 10)
            #expect(rescued, "stop still did not complete after the original listener was woken")
            #expect(stop.threadFinishedAtReturn == true, "rescued stop returned before thread exit")
            #expect(thread?.isFinished == true)
        }
        if let setupError { throw setupError }
    }

    @Test("stop returns only after the accept thread has exited", .timeLimit(.minutes(1)))
    func stopReturnsOnlyAfterAcceptThreadExits() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let channel = ControlChannel(api: makeControlAPI(), socketPath: path)
        defer { Task { await channel.stop() } }

        try await channel.start()
        let thread = try #require(await channel.capturedAcceptThreadForTest(),
                                  "accept thread not found on a started ControlChannel")
        // A reply proves the accept loop took the connection and served it.
        let probe = await udsRoundTripToClose(socketPath: path, request: "/api/control/bogus\n")
        #expect(probe.contains("\"ok\":false"))

        await channel.stop()
        #expect(thread.isFinished, "accept thread still running when stop() returned")
        #expect(!FileManager.default.fileExists(atPath: path))
    }

    @Test("a repeated stop is a safe no-op after the accept thread has exited", .timeLimit(.minutes(1)))
    func repeatedStopIsSafe() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let channel = ControlChannel(api: makeControlAPI(), socketPath: path)
        defer { Task { await channel.stop() } }

        // A stop before any start is a no-op: there is no thread to wait for, and the
        // channel must still start normally afterwards.
        let beforeStart = BoundedControlStop(channel: channel, thread: nil)
        let beforeStartReturned = await beforeStart.wait(seconds: 5)
        #expect(beforeStartReturned, "stop before start() did not return")

        try await channel.start()
        let thread = try #require(await channel.capturedAcceptThreadForTest(),
                                  "accept thread not found on a started ControlChannel")
        let probe = await udsRoundTripToClose(socketPath: path, request: "/api/control/bogus\n")
        #expect(probe.contains("\"ok\":false"))
        await channel.stop()
        #expect(thread.isFinished, "accept thread still running after the first stop()")

        // Two more stops return, and the thread stays finished.
        await channel.stop()
        await channel.stop()
        #expect(thread.isFinished, "accept thread restarted or unfinished after repeated stop()")
        #expect(!FileManager.default.fileExists(atPath: path))
    }

    @Test("concurrent stops both observe the accept thread's completed exit", .timeLimit(.minutes(1)))
    func concurrentStopsWaitForAcceptThreadExit() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let channel = ControlChannel(api: makeControlAPI(), socketPath: path)
        defer { Task { await channel.stop() } }
        try await channel.start()
        let thread = try #require(await channel.capturedAcceptThreadForTest())
        let probe = await udsRoundTripToClose(socketPath: path, request: "/api/control/bogus\n")
        #expect(probe.contains("\"ok\":false"))

        async let first: Void = {
            await channel.stop()
            #expect(thread.isFinished, "first stop returned before thread exit")
        }()
        async let second: Void = {
            await channel.stop()
            #expect(thread.isFinished, "second stop returned before thread exit")
        }()
        _ = await (first, second)
        #expect(!FileManager.default.fileExists(atPath: path))
    }

    @Test("start, stop, and start again each serve and then join their own accept thread",
          .timeLimit(.minutes(1)))
    func restartStopCycleJoinsEachAcceptThread() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let channel = ControlChannel(api: makeControlAPI(), socketPath: path)
        defer { Task { await channel.stop() } }

        for cycle in 1...2 {
            try await channel.start()
            let thread = try #require(await channel.capturedAcceptThreadForTest(),
                                      "cycle \(cycle): accept thread not found on a started ControlChannel")
            let probe = await udsRoundTripToClose(socketPath: path, request: "/api/control/bogus\n")
            #expect(probe.contains("\"ok\":false"), "cycle \(cycle): the accept loop did not answer")

            await channel.stop()
            #expect(thread.isFinished, "cycle \(cycle): accept thread still running after stop()")
            #expect(!FileManager.default.fileExists(atPath: path), "cycle \(cycle): socket file left behind")
        }
    }
}
