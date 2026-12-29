// ControlChannelLifecycleTests+HeldConnection.swift
//
// Accept-thread lifecycle, continued: stop serves a connection held between accept and serve.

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

extension ControlChannelLifecycleTests {

    // The accept thread takes the connection (acceptOne returns) and parks in the accepted-
    // connection hook. stop() clears the running flag while the connection is parked. The gate
    // then lets the accept thread hand the taken connection to serve, and the verb must still
    // dispatch, reply, and close before stop() returns. Dispatch cannot be entered before the
    // gate opens, because the parked accept thread is the only handoff, so the order record is
    // exact. The name pairs with the Rust test of the same name. Here the accept precedes the
    // clear, and the handoff follows it.
    //
    // Duration: a passing run completes in milliseconds. The 10 s bounds in the body are upper
    // bounds on event waits and on the client's read deadline, not waits the passing path
    // performs, because each wait returns as soon as its event fires. They exist for a failing
    // run. A dropped held connection never dispatches, so the dispatch wait runs to its bound
    // once and the test reports an assertion instead of hanging. That one bound is why a
    // failing run can take about 10 s.
    @Test("stop serves a connection held between accept and serve",
          .timeLimit(.minutes(1)))
    func stopServesConnectionHeldBetweenAcceptAndServe() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        // A started manager, so the served verb is a real monitoring write whose effect is observable.
        let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds")))
        try await manager.start()
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: controlChannelTestToken,
                              startInstant: Date(timeIntervalSince1970: 1000))
        let channel = ControlChannel(api: api, socketPath: path)

        // Each entry is appended only after the event it names, so the record is ordered.
        let order = EventOrderLog()
        let parked = BoundedEvent()
        let dispatched = BoundedEvent()
        let probe = AcceptedProbeBox()
        // Holds the accept thread after the accept. Its timeout is a backstop, so a failed test
        // cannot park the accept thread forever. The normal release is the signal in the body.
        let gate = DispatchSemaphore(value: 0)

        await api.setControlDispatchEntryHook { reported in
            order.append("dispatch-entered:\(reported)")
            dispatched.fire()
        }
        // Runs synchronously on the accept thread, which is a Foundation Thread with no
        // suspension point, so the hold is a blocking wait on the gate rather than an await.
        await channel.setAcceptedConnectionHook { isRunning in
            probe.set(isRunning)
            order.append("accepted-parked")
            parked.fire()
            _ = gate.wait(timeout: .now() + .seconds(10))
            order.append("probe-after-gate=\(isRunning())")
        }

        // A failed #require throws out of this block while the accept thread may be parked.
        // Every exit path therefore releases the gate and joins stop, in the cleanup below.
        var stop: BoundedControlStop?
        var failure: (any Error)?
        do {
            try await channel.start()
            let thread = try #require(await channel.capturedAcceptThreadForTest(),
                                      "accept thread not found on a started ControlChannel")
            // The client connects against the listen backlog. It reads through the reply's
            // newline or EOF, bounded by its own receive deadline.
            let reply = Task {
                await udsRoundTrip(socketPath: path, request: "/api/control/monitoring/off\n",
                                   timeoutSeconds: 10)
            }
            let isParked = await parked.wait(upTo: 10)
            try #require(isParked, "the accepted connection never reached the accepted-connection hook")
            // The accept thread is blocked inside the hook, so it cannot have exited.
            #expect(!thread.isFinished, "the accept thread exited while it held the accepted connection")
            let isRunningProbe = try #require(probe.current, "the accepted-connection hook did not install its probe")
            // The accept thread is parked after the accept and before any stop() call, so the
            // running flag is still set at the moment the connection is held.
            #expect(isRunningProbe(), "the running flag was already clear when the connection was accepted")

            let stopper = BoundedControlStop(channel: channel, thread: thread)
            stop = stopper
            let cleared = await pollUntil(seconds: 5) { !isRunningProbe() }
            try #require(cleared, "stop() did not clear the running flag while the connection was parked")
            order.append("running-cleared")
            #expect(order.snapshot == ["accepted-parked", "running-cleared"],
                    "dispatch was entered before the gate opened; observed order: \(order.snapshot)")
            // The verb has not been dispatched, so the monitoring state is still the seeded ON.
            #expect(try await manager.isMonitoring() == true,
                    "monitoring changed while the connection was held before the gate opened")
            #expect(stopper.threadFinishedAtReturn == nil,
                    "stop must not return while an accepted request is held before serving")

            // Open the gate. The accept thread now hands over the connection it already took.
            gate.signal()
            let dispatchedInTime = await dispatched.wait(upTo: 10)
            #expect(dispatchedInTime, "the accepted connection was never dispatched after the gate opened")
            let replyText = await reply.value
            #expect(replyText == #"{"detail":"monitoring: OFF","ok":true}"# + "\n",
                    "the accepted connection did not get the exact monitoring OFF reply; reply: \(replyText)")
            let stopReturned = await stopper.wait(seconds: 10)
            #expect(stopReturned, "stop() did not return after the accepted connection was served")
            #expect(stopper.threadFinishedAtReturn == true, "stop returned before the accept thread exited")
            #expect(order.snapshot == [
                "accepted-parked",
                "running-cleared",
                "probe-after-gate=false",
                "dispatch-entered:/api/control/monitoring/off",
            ], "observed order: \(order.snapshot)")
            #expect(try await manager.isMonitoring() == false,
                    "the served monitoring verb did not take effect")
        } catch {
            failure = error
        }

        // Join on every exit path. The gate is released first. A second signal after the single
        // waiter has resumed only raises the count. Then the stop task is awaited with a bound,
        // so a hung stop cannot hang the test process. If no stop task was started, the channel
        // is joined directly; stop is idempotent and concurrent-safe.
        gate.signal()
        if let stopper = stop {
            _ = await stopper.wait(seconds: 10)
        } else {
            await channel.stop()
        }
        await manager.stop()
        if let failure { throw failure }
    }
}
