// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import Foundation

extension FirstPartyDaemonAuthenticator {

    /// One POST to the loopback daemon: one response, no redirects ever, the
    /// head judged before a single body byte is read, and a hard body cap.
    ///
    /// `internal`, and the URL pin is the CALLER's responsibility —
    /// `pinnedLoopbackExchange` is the only production caller and applies it
    /// first. Nothing public reaches this.
    ///
    /// WHY THIS IS A RAW SOCKET AND NOT `URLSession`.
    ///
    /// An unacceptable response — a redirect, a wrong status, a wrong media
    /// type — must cost the peer its body. `URLSession` consumes a 3xx body as
    /// part of redirect processing, BEFORE `willPerformHTTPRedirection` and before
    /// any response-disposition callback that could cancel, so the whole body
    /// always transfers first.
    ///
    /// This lane does not need what `URLSession` provides. It is loopback-only,
    /// plaintext by contract, one exact endpoint, one request, one response,
    /// no cookies, no cache, no credentials, no redirects wanted, and payloads of
    /// a few hundred bytes. Reading the status line and headers before deciding
    /// whether to read a body is trivial over a socket and impossible above
    /// `URLSession`, so the socket is the simpler tool as well as the correct one.
    ///
    /// A redirect is not "refused" here so much as unrepresentable: this reads
    /// exactly one response and follows nothing.
    static func boundedNonRedirectingPost(
        url: URL, body: Data, timeout: TimeInterval = 30,
        afterSocketRegistration: (@Sendable () -> Void)? = nil
    ) async throws -> (status: Int, contentType: String, body: Data) {
        guard let host = url.host, host == "127.0.0.1", let port = url.port else {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        let target = url.path.isEmpty ? "/" : url.path

        // ONE ABSOLUTE DEADLINE for the whole exchange.
        //
        // `SO_RCVTIMEO` alone is a PER-READ timeout, and the head is read a byte
        // at a time — so a peer dripping one byte every 29 seconds satisfies
        // every individual read forever and pins a GCD worker indefinitely. The
        // bound has to be on the exchange, not on any single syscall, so each
        // read's timeout is set to what remains of this deadline and expiry is
        // checked between reads.
        // Finite and positive before the conversion: `UInt64(_:)` traps on NaN
        // and on infinity, and this value is a parameter.
        guard timeout.isFinite, timeout > 0 else {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        let budgetNanoseconds = min(timeout, 3600) * 1_000_000_000
        let deadline = DispatchTime.now().uptimeNanoseconds + UInt64(budgetNanoseconds)

        // A blocking read does not observe Swift task cancellation. The owner
        // lets the cancellation handler `shutdown()` the socket that is
        // currently registered, which unblocks the worker immediately. Only the
        // worker ever CLOSES the descriptor, and it unregisters before doing so,
        // so a cancellation arriving late cannot shut down a descriptor the
        // kernel has since reissued to someone else.
        let owner = LoopbackSocketOwner()
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation {
                (continuation: CheckedContinuation<(Int, String, Data), Error>) in
                DispatchQueue.global(qos: .userInitiated).async {
                    do {
                        continuation.resume(returning: try performLoopbackExchange(
                            host: host, port: port, target: target,
                            body: body, deadline: deadline, owner: owner,
                            afterSocketRegistration: afterSocketRegistration
                        ))
                    } catch {
                        continuation.resume(throwing: error)
                    }
                }
            }
        } onCancel: {
            owner.shutdownNow()
        }
    }
}

#endif // os(macOS)
