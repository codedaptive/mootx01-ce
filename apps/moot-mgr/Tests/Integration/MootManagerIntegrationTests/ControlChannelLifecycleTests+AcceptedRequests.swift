// Test file over 150 lines: an extension of the ControlChannelLifecycleTests suite (small-files rule 4 allows tests to 300).
// ControlChannelLifecycleTests+AcceptedRequests.swift
//
// Accept-thread lifecycle, continued: stop waits for an accepted request's reply and
// close, and a complete line written before the client closes is dispatched.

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

    // A request the accept loop has admitted must finish before stop() returns: its verb
    // completes, its reply is written, and its descriptor closes. The verb is held inside
    // the real dispatch, so only that request's completion can let stop() return. A stop
    // that ignores the admitted request returns while the verb is still held.
    @Test("stop waits for an accepted request's reply and close before returning",
          .timeLimit(.minutes(1)))
    func stopWaitsForAcceptedRequestReply() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        // A started manager, so the held verb is a real monitoring write whose effect
        // is observable once the hold is released.
        let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds")))
        try await manager.start()
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: controlChannelTestToken,
                              startInstant: Date(timeIntervalSince1970: 1000))
        let channel = ControlChannel(api: api, socketPath: path)
        // Release the hold on every exit path, including a failed #require. Stop the
        // channel too, so an early failure cannot leave its accept thread running.
        let released = BoundedEvent()
        defer {
            released.fire()
            Task { await channel.stop() }
        }

        // The hold. Report that the verb reached the real dispatch, then suspend inside
        // it until the test releases it. The 30 s wait is a backstop only; the defer
        // above is the normal release.
        let reached = BoundedEvent()
        await api.setControlDispatchEntryHook { _ in
            reached.fire()
            _ = await released.wait(upTo: 30)
        }

        // The ordered record of the two observations that matter: the server's reply
        // write and close (serve-closed), then stop() returning (stop-returned).
        let order = EventOrderLog()
        let serveClosed = BoundedEvent()
        let stopReturned = BoundedEvent()

        try await channel.start()
        let thread = try #require(await channel.capturedAcceptThreadForTest(),
                                  "accept thread not found on a started ControlChannel")
        await channel.setServeCompletionHook {
            order.append("serve-closed")
            serveClosed.fire()
        }

        // The request goes through the real path: connect, accept, read, dispatch.
        let reply = Task {
            await udsRoundTrip(socketPath: path, request: "/api/control/monitoring/off\n",
                               timeoutSeconds: 30)
        }
        let entered = await reached.wait(upTo: 10)
        try #require(entered, "the monitoring verb did not reach the real dispatch")
        // Accepted and inside dispatch. The accept thread is still running, so stop has not begun.
        #expect(!thread.isFinished, "the accept thread exited before stop() was called")

        let stopTask = Task {
            await channel.stop()
            order.append("stop-returned")
            stopReturned.fire()
        }

        // stop() has begun once the accept thread exits. A Foundation Thread has no
        // completion event, so this is a bounded poll of its isFinished.
        let acceptExited = await pollUntil(seconds: 5) { thread.isFinished }
        #expect(acceptExited, "the accept thread did not exit after stop() began")

        // While the verb is held, stop() must not return. Without the held request,
        // stop() returns within milliseconds of the accept thread's exit, so this 1 s
        // window is a generous bound. The window does not release the hold.
        let returnedWhileHeld = await stopReturned.wait(upTo: 1)
        #expect(!returnedWhileHeld,
                "stop() returned while the accepted monitoring verb was still held")
        // The held verb has not yet taken effect.
        #expect(try await manager.isMonitoring() == true,
                "monitoring changed while the verb was still held")

        // Release the verb. The reply, then the close, then the stop return.
        released.fire()
        let replyText = await reply.value
        #expect(replyText.contains("\"ok\":true"),
                "the released monitoring verb did not reply ok:true")
        let stopped = await stopReturned.wait(upTo: 10)
        #expect(stopped, "stop() did not return after the held request completed")
        let closed = await serveClosed.wait(upTo: 10)
        #expect(closed, "the server never reported the reply's close")
        #expect(order.snapshot == ["serve-closed", "stop-returned"],
                "stop() returned before the reply was written and closed; observed order: \(order.snapshot)")
        #expect(try await manager.isMonitoring() == false,
                "the released monitoring verb did not take effect")

        if stopped { await stopTask.value }
        await manager.stop()
    }

    @Test("a complete line written before the client closes is dispatched",
          .timeLimit(.minutes(1)))
    func completeLineBeforeClientCloseIsDispatched() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds")))
        try await manager.start()
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: controlChannelTestToken,
                              startInstant: Date(timeIntervalSince1970: 1000))
        let channel = ControlChannel(api: api, socketPath: path)
        let parked = BoundedEvent()
        let served = BoundedEvent()
        let gate = DispatchSemaphore(value: 0)
        // Hold serving until the complete request is buffered and the client has closed.
        await channel.setAcceptedConnectionHook { _ in
            parked.fire()
            _ = gate.wait(timeout: .now() + .seconds(10))
        }
        await channel.setServeCompletionHook { served.fire() }

        var failure: (any Error)?
        do {
            #expect(try await manager.isMonitoring() == true)
            try await channel.start()
            let fd = socket(AF_UNIX, SOCK_STREAM, 0)
            try #require(fd >= 0)
            do {
                defer { close(fd) }
                var address = sockaddr_un()
                address.sun_family = sa_family_t(AF_UNIX)
                let capacity = MemoryLayout.size(ofValue: address.sun_path)
                _ = path.withCString { source in
                    withUnsafeMutablePointer(to: &address.sun_path) { destination in
                        destination.withMemoryRebound(to: CChar.self, capacity: capacity) {
                            strncpy($0, source, capacity - 1)
                        }
                    }
                }
                let connected = withUnsafePointer(to: &address) { pointer in
                    pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                        connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
                    }
                }
                try #require(connected == 0)
                try #require(await parked.wait(upTo: 10), "accept hook was not reached")
                let request = "/api/control/monitoring/off\n"
                let sent = request.utf8CString.withUnsafeBytes { bytes in
                    write(fd, bytes.baseAddress, bytes.count - 1)
                }
                try #require(sent == request.utf8.count, "request was not fully written")
            }
            gate.signal()
            try #require(await served.wait(upTo: 10), "serving did not finish")
            #expect(try await manager.isMonitoring() == false)
        } catch {
            failure = error
        }
        gate.signal()
        await channel.stop()
        await manager.stop()
        if let failure { throw failure }
    }
}
