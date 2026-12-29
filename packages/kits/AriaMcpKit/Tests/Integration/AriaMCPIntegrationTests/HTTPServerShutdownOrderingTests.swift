// Integration test: it binds a real loopback listener (rule 11; S-480: binding,
// connecting or exchanging bytes over a socket is integration). It checks that
// `serve(withFD:)` returns after its task is cancelled and that the listening fd
// is closed when it does. The 120 s wait is a stop against a hang, not a bound under
// test; the 50 ms pause only gives the accept thread time to park, and the test does
// not depend on it.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("HTTP transport — serve(withFD:) shutdown ordering", .serialized)
struct HTTPServerShutdownOrderingTests {

    private func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-lane-separation-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        return ARIA_MCPDispatcher(
            info: ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "1.1.0"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
    }

    // MARK: - Cooperative shutdown ordering

    /// Verify that `serve(withFD:)` returns ONLY after the accept thread exits.
    ///
    /// The test:
    ///   1. Binds a real OS-assigned loopback TCP socket so `listenLoopbackTCP` is
    ///      exercised (the same path production uses).
    ///   2. Starts `serve(withFD:)` in a Task.
    ///   3. Waits briefly to give the accept thread time to park in
    ///      `poll(2)`.
    ///   4. Cancels the task — triggers the stop flag (release) + one byte on the wake pipe; the accept thread closes the fd.
    ///   5. Waits up to 120 seconds on a dedicated thread for a task to signal
    ///      that `serve(withFD:)` returned.
    ///   6. Asserts the fd is closed: `getsockname` on the fd fails for any reason (the fd
    ///      is closed, or its number was recycled to a non-socket), returns an unrelated
    ///      socket (recycled, therefore ours was closed), or returns a port that differs
    ///      from the bound port (recycled again).  Only a successful `getsockname` that
    ///      returns the same port as we bound fails the test.
    ///
    /// The dedicated thread bounds the semaphore wait without using the cooperative
    /// pool or GCD global queues. Signalling completion and resuming the test still
    /// require task scheduling. The 120-second allowance provides headroom under load.
    @Test("serve(withFD:) joins the accept loop and closes the listening socket on task cancellation")
    func stopWithNoClientJoinsAcceptLoopAndClosesTheListeningSocket() async throws {
        let dispatcher = try await makeDispatcher()
        let server = HTTPServer(
            dispatcher: dispatcher,
            port: 0,
            // Use isolated gate instances so this test cannot affect concurrent tests.
            concurrencyGate: ConcurrencyGate(maxConcurrent: 4, maxQueued: 8),
            sseConcurrencyGate: ConcurrencyGate(maxConcurrent: 2, maxQueued: 0)
        )

        // Bind the listen socket.  Capture the port so we can use it later for
        // fd-identity verification: after serve(withFD:) returns the fd must not still
        // name our listening socket.
        let (fd, boundPort) = try server.bind()

        // Pin the socket family at bind time.  The identity assertion near the end
        // of this test (the #expect on addr.sin_family / observedPort) is disarmed,
        // not broken, if the listener ever switches to AF_INET6: the left conjunct
        // `addr.sin_family != sa_family_t(AF_INET)` becomes permanently true and the
        // assertion passes regardless of whether close(fd) ran.  A family change
        // caught here stops the test immediately rather than letting it silently
        // succeed without exercising the close guarantee.
        var bindAddr = sockaddr_in()
        var bindAddrLen = socklen_t(MemoryLayout<sockaddr_in>.size)
        let bindFamilyResult = withUnsafeMutablePointer(to: &bindAddr) { addrPtr in
            addrPtr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                getsockname(fd, sa, &bindAddrLen)
            }
        }
        try #require(
            bindFamilyResult == 0 && bindAddr.sin_family == sa_family_t(AF_INET),
            "listener is not AF_INET at bind time; the end-of-test fd-identity assertion would be permanently satisfied and would stop testing anything"
        )

        // Launch serve(withFD:) in a detached Task.  Detached so the test's own
        // cancellation context does not propagate here inadvertently.
        let serveTask = Task.detached {
            await server.serve(withFD: fd)
        }

        // Give the accept thread a moment to park in poll(2) on the non-blocking
        // listen fd; scheduling can delay it beyond this 50 ms pause.
        try await Task.sleep(nanoseconds: 50_000_000)

        // Cancel the serve task — this triggers the cooperative shutdown sequence:
        // stop flag → pipe byte → accept thread wakes, breaks, closes the fd,
        // signals threadDone — serve(withFD:) returns.
        serveTask.cancel()

        // The dedicated thread resumes the continuation exactly once after a signal
        // or timeout, so a hung serve task cannot keep the semaphore wait open.
        // The signalling task still needs scheduling; allow headroom under load.
        let returned = await withCheckedContinuation { (continuation: CheckedContinuation<Bool, Never>) in
            let shutdownComplete = DispatchSemaphore(value: 0)
            Task {
                await serveTask.value
                shutdownComplete.signal()
            }
            Thread {
                continuation.resume(returning: shutdownComplete.wait(timeout: .now() + 120) == .success)
            }.start()
        }
        try #require(returned, "serve(withFD:) did not return within 120 seconds of cancellation")

        // Identity check: verify the fd does NOT still name our listening socket.
        //
        // write(2) cannot answer this question.  Once close(fd) frees the fd NUMBER,
        // any other test that creates a socket (the suites run in parallel) can be
        // handed that same number.  write(2) to a fresh unconnected TCP socket fails
        // with ENOTCONN — the identical result a live but unconnected listening socket
        // gives — so an errno probe cannot tell "our fd was never closed" from "our fd
        // number now belongs to someone else".
        //
        // getsockname(2) answers it, because it reports IDENTITY rather than a failure
        // mode.  Against the port captured at bind() time:
        //   • fails, any errno   → the fd number does not name a live socket, so our
        //                          descriptor was released — the check passes.
        //   • port != boundPort  → the number was recycled to a different socket, which
        //                          can only happen after our close — the check passes.
        //   • port == boundPort  → the fd still names OUR listening socket — the check
        //                          fails.  This is the only failing case.
        //
        // The decision rests on the return value alone, so no errno is read and nothing
        // here depends on errno surviving a call into the Swift Testing runtime.
        var addr = sockaddr_in()
        var addrLen = socklen_t(MemoryLayout<sockaddr_in>.size)
        let gsnResult = withUnsafeMutablePointer(to: &addr) { addrPtr in
            addrPtr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                getsockname(fd, sa, &addrLen)
            }
        }

        if gsnResult == 0 {
            // getsockname succeeded: the fd number is live.  Check whether it still
            // names our socket.  If the port matches boundPort the fd was NOT closed,
            // which fails the test.
            let observedPort = UInt16(bigEndian: addr.sin_port)
            // The listener is AF_INET because POSIXSocket.listenLoopbackTCP creates an
            // AF_INET socket and binds a sockaddr_in (LoopbackHTTP's
            // POSIXSocket.swift), so a non-AF_INET result at this fd number
            // means the number was recycled.
            // The bind-time #require above pins this assumption: if the family ever
            // changes the test fails there, keeping this assertion honest.
            #expect(
                addr.sin_family != sa_family_t(AF_INET) || observedPort != boundPort,
                """
                F6 violated: serve(withFD:) returned but the fd still names our \
                listening socket (port \(observedPort) == bound port \(boundPort)); \
                close(fd) did not complete before serve(withFD:) returned
                """
            )
        }
        // gsnResult == -1: getsockname failed, so the fd number does not name a live
        // socket and our descriptor was released.  The check passes without an
        // assertion, and the specific errno would not change that conclusion.
    }
}
