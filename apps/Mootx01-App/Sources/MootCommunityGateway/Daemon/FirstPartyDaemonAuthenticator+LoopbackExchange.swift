// Kept over 150 lines: performLoopbackExchange is one blocking socket exchange whose
// body cannot be split without changing its logic.
//
// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

extension FirstPartyDaemonAuthenticator {

    /// The blocking half of `boundedNonRedirectingPost`.
    static func performLoopbackExchange(
        host: String, port: Int, target: String, body: Data,
        deadline: UInt64, owner: LoopbackSocketOwner,
        afterSocketRegistration: (@Sendable () -> Void)?
    ) throws -> (status: Int, contentType: String, body: Data) {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw FirstPartyAuthenticationError.challengeFailed }
        // Refused when cancellation already landed: close and throw before
        // connecting, rather than running an exchange nobody is waiting for.
        guard owner.register(fd) else {
            close(fd)
            throw FirstPartyAuthenticationError.challengeFailed
        }
        // Internal deterministic race seam. Production passes nil; the focused
        // regression parks here so cancellation lands while the descriptor is
        // registered but still unconnected.
        afterSocketRegistration?()
        // Closed on EVERY exit, including the throws below. That close is what
        // costs a misbehaving peer its body: it happens while the peer is still
        // writing, before this code has read any of it. Unregistering first
        // keeps this the sole closer.
        defer {
            owner.unregister()
            close(fd)
        }

        /// Remaining time, or nil once the exchange deadline has passed.
        func remaining() -> timeval? {
            let now = DispatchTime.now().uptimeNanoseconds
            guard now < deadline else { return nil }
            let left = deadline - now
            // Under a microsecond counts as EXPIRED. Truncating it would yield
            // `timeval(0, 0)`, which does not mean "expire immediately" — it
            // means "no timeout at all", reinstating the indefinite blocking
            // read this whole deadline exists to prevent.
            guard left >= 1_000 else { return nil }
            let seconds = Int(left / 1_000_000_000)
            // Clamp the sub-second remainder to at least 1 µs for the same
            // reason: a positive remainder must never arm as zero.
            let microseconds = max(Int32((left % 1_000_000_000) / 1_000), seconds == 0 ? 1 : 0)
            return timeval(tv_sec: seconds, tv_usec: microseconds)
        }
        /// Re-arm both socket timeouts to what is LEFT of the exchange deadline.
        func armTimeouts() throws {
            guard var left = remaining() else {
                throw FirstPartyAuthenticationError.challengeFailed
            }
            // BOTH must install. A failed setsockopt would leave the socket
            // with no timeout at all, reintroducing the unbounded blocking read
            // the absolute deadline exists to prevent — the deadline checks
            // between reads cannot help while a single read is parked forever.
            let receiveArmed = setsockopt(
                fd, SOL_SOCKET, SO_RCVTIMEO, &left, socklen_t(MemoryLayout<timeval>.size)
            )
            let sendArmed = setsockopt(
                fd, SOL_SOCKET, SO_SNDTIMEO, &left, socklen_t(MemoryLayout<timeval>.size)
            )
            guard receiveArmed == 0, sendArmed == 0 else {
                throw FirstPartyAuthenticationError.challengeFailed
            }
        }
        try armTimeouts()
        // A peer that vanishes mid-write must yield an error, not a signal.
        var noSigPipe: Int32 = 1
        guard setsockopt(
            fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe,
            socklen_t(MemoryLayout<Int32>.size)
        ) == 0 else {
            // Continuing would make the `write` calls below process-fatal on a
            // disappearing peer, so inability to install the protection is an
            // exchange failure rather than a best-effort condition.
            throw FirstPartyAuthenticationError.challengeFailed
        }

        var address = sockaddr_in()
        address.sin_family = sa_family_t(AF_INET)
        address.sin_port = UInt16(port).bigEndian
        address.sin_addr.s_addr = inet_addr(host)
        let connected = withUnsafePointer(to: &address) { pointer in
            pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard connected == 0 else { throw FirstPartyAuthenticationError.challengeFailed }
        // `shutdown()` during the unconnected interval can fail with ENOTCONN
        // and does not guarantee that this successful connect was interrupted.
        // Synchronize with the cancellation latch before sending credentials.
        guard owner.connectionEstablished(fd) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        var request = "\(FirstPartyAuthProtocol.requestMethod) \(target) HTTP/1.1\r\n"
        request += "Host: \(host):\(port)\r\n"
        request += "Content-Type: \(FirstPartyAuthProtocol.contentType)\r\n"
        request += "Content-Length: \(body.count)\r\n"
        request += "Connection: close\r\n\r\n"
        guard writeAll(fd, Data(request.utf8)), writeAll(fd, body) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // Read ONLY the head, ONE BYTE AT A TIME.
        //
        // A chunked read would pull body bytes into the header buffer, so the
        // "we have not read any body" claim would be false the moment a peer
        // sent headers and body in one segment. Byte-at-a-time costs nothing on
        // a loopback handshake of a few hundred bytes and makes the boundary
        // exact: when the terminator is seen, precisely the head has been
        // consumed and not one byte more.
        let terminator: [UInt8] = [0x0D, 0x0A, 0x0D, 0x0A]
        var head = [UInt8]()
        while true {
            // Cap enforced AT the terminator search, so a peer cannot stream
            // headers forever.
            if head.count >= FirstPartyAuthProtocol.handshakeMaxBodyBytes {
                throw FirstPartyAuthenticationError.challengeFailed
            }
            // Re-armed every byte, always against the SAME absolute deadline,
            // so a drip peer runs the exchange out of time rather than
            // refreshing a per-read window forever.
            try armTimeouts()
            var byte: UInt8 = 0
            let n = read(fd, &byte, 1)
            guard n == 1 else { throw FirstPartyAuthenticationError.challengeFailed }
            head.append(byte)
            if head.count >= 4, Array(head.suffix(4)) == terminator { break }
        }
        guard let headText = String(bytes: head.dropLast(4), encoding: .utf8),
              headText.allSatisfy({ $0.isASCII }) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        let lines = headText.components(separatedBy: "\r\n")
        guard let statusLine = lines.first else { throw FirstPartyAuthenticationError.challengeFailed }

        // Exactly `HTTP/1.1 <3 digits> [reason]`. A lenient status parse is how
        // a client ends up agreeing with a peer about a response neither of them
        // described the same way.
        let statusTokens = statusLine.split(separator: " ", omittingEmptySubsequences: false)
        guard statusTokens.count >= 2, statusTokens[0] == "HTTP/1.1" else {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        let statusToken = statusTokens[1]
        guard statusToken.count == 3, statusToken.allSatisfy({ $0.isASCII && $0.isNumber }),
              let status = Int(statusToken) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // Parsed duplicate-preserving so that duplicates can be REFUSED below
        // rather than silently resolved last-wins — the same discipline the
        // server's strict request parser applies, for the same reason.
        var fields: [(name: String, value: String)] = []
        for line in lines.dropFirst() {
            if line.isEmpty { continue }
            // No obsolete line folding.
            guard let first = line.first, first != " ", first != "\t" else {
                throw FirstPartyAuthenticationError.challengeFailed
            }
            guard let colon = line.firstIndex(of: ":") else {
                throw FirstPartyAuthenticationError.challengeFailed
            }
            let rawName = String(line[line.startIndex..<colon])
            // No whitespace between field name and colon, and token characters only.
            guard !rawName.isEmpty,
                  rawName.allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || "!#$%&'*+-.^_`|~".contains($0)) })
            else { throw FirstPartyAuthenticationError.challengeFailed }
            let value = String(line[line.index(after: colon)...])
                .trimmingCharacters(in: CharacterSet(charactersIn: " \t"))
            fields.append((rawName.lowercased(), value))
        }

        // ANY duplicated field name is refused, not just the two this code
        // reads: a response whose meaning depends on which copy of a field a
        // parser keeps is ambiguous whatever the field is.
        var seen = Set<String>()
        for field in fields {
            guard seen.insert(field.name).inserted else {
                throw FirstPartyAuthenticationError.challengeFailed
            }
        }
        func singleValue(_ name: String) -> String? {
            fields.first { $0.name == name }?.value
        }

        // Transfer-Encoding is not spoken on this lane; accepting it alongside
        // Content-Length is the request-smuggling shape.
        guard !fields.contains(where: { $0.name == "transfer-encoding" }) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // THE HEAD GATE. Nothing below has read a body byte, so a throw here
        // closes the connection while the peer is still writing. A 3xx lands
        // here like any other unacceptable status: this reads one response and
        // follows nothing, so there is no redirect handling to be pre-empted by.
        guard let contentType = singleValue("content-type") else {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        guard status == 200, FirstPartyAuthProtocol.isExactContentType(contentType) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // Exactly one strict-decimal Content-Length, within the cap.
        guard let rawLength = singleValue("content-length"),
              !rawLength.isEmpty,
              rawLength.allSatisfy({ $0.isASCII && $0.isNumber }),
              rawLength.count == 1 || rawLength.first != "0",
              let declared = Int(rawLength),
              declared <= FirstPartyAuthProtocol.handshakeMaxBodyBytes else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // Only now is a body read, and only exactly as many bytes as declared.
        var responseBody = Data()
        responseBody.reserveCapacity(declared)
        while responseBody.count < declared {
            try armTimeouts()
            var chunk = [UInt8](repeating: 0, count: 4096)
            let n = read(fd, &chunk, min(chunk.count, declared - responseBody.count))
            guard n > 0 else { throw FirstPartyAuthenticationError.challengeFailed }
            responseBody.append(contentsOf: chunk[0..<n])
        }
        return (status, contentType, responseBody)
    }

    /// Write every byte or report failure.
    private static func writeAll(_ fd: Int32, _ data: Data) -> Bool {
        var sent = 0
        return data.withUnsafeBytes { raw in
            while sent < raw.count {
                let n = write(fd, raw.baseAddress!.advanced(by: sent), raw.count - sent)
                if n <= 0 { return false }
                sent += n
            }
            return true
        }
    }
}

#endif // os(macOS)
